use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use frank_api::app::build_router;
use frank_api::config::{AppConfig, FirestoreConfig};
use frank_api::firestore::FirestoreService;
use serde_json::{Value, json};
use tower::ServiceExt;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn lookup_from<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |key| {
        pairs
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| (*v).to_owned())
    }
}

async fn mock_query(server: &MockServer, response: ResponseTemplate) {
    Mock::given(method("POST"))
        .and(path(
            "/v1/projects/test-project/databases/(default)/documents:runQuery",
        ))
        .respond_with(response)
        .mount(server)
        .await;
}

fn test_app(server: &MockServer) -> axum::Router {
    test_app_with_ttl(server, Duration::from_secs(300))
}

fn test_app_with_ttl(server: &MockServer, cache_ttl: Duration) -> axum::Router {
    let firestore = FirestoreService::with_base_url(format!("{}/v1", server.uri()), "test-project");
    build_router(firestore, Vec::new(), cache_ttl)
}

#[test]
fn app_config_resolves_defaults_and_custom_values() {
    let defaults = AppConfig::from_lookup(lookup_from(&[]));
    assert_eq!(defaults.port, 8000);
    assert_eq!(defaults.log_level, "error");
    assert_eq!(defaults.cache_ttl, Duration::from_secs(300));
    assert!(defaults.allowed_origins.is_empty());
    assert_eq!(
        defaults.firestore,
        FirestoreConfig::Gcp { project_id: None }
    );

    let custom = AppConfig::from_lookup(lookup_from(&[
        ("PORT", "9090"),
        ("LOG_LEVEL", "info"),
        ("CACHE_TTL_SECONDS", "600"),
        (
            "ALLOWED_ORIGINS",
            "https://web.example, https://preview.example ;  ",
        ),
        ("FIRESTORE_EMULATOR_HOST", "localhost:8080"),
    ]));
    assert_eq!(custom.port, 9090);
    assert_eq!(custom.log_level, "info");
    assert_eq!(custom.cache_ttl, Duration::from_secs(600));
    assert_eq!(
        custom.allowed_origins,
        vec!["https://web.example", "https://preview.example"]
    );
    assert_eq!(
        custom.firestore,
        FirestoreConfig::Emulator {
            base_url: "http://localhost:8080/v1".to_owned(),
            project_id: "demo-project".to_owned(),
        }
    );

    let http_emu = AppConfig::from_lookup(lookup_from(&[
        ("FIRESTORE_EMULATOR_HOST", "http://127.0.0.1:8080/"),
        ("GOOGLE_CLOUD_PROJECT", "my-project"),
    ]));
    assert_eq!(
        http_emu.firestore,
        FirestoreConfig::Emulator {
            base_url: "http://127.0.0.1:8080/v1".to_owned(),
            project_id: "my-project".to_owned(),
        }
    );

    let tls_emu = AppConfig::from_lookup(lookup_from(&[
        ("FIRESTORE_EMULATOR_HOST", "https://emulator.local/"),
        ("GCP_PROJECT", "fallback-project"),
    ]));
    assert_eq!(
        tls_emu.firestore,
        FirestoreConfig::Emulator {
            base_url: "https://emulator.local/v1".to_owned(),
            project_id: "fallback-project".to_owned(),
        }
    );
}

#[tokio::test]
async fn get_educations_returns_entries() {
    let server = MockServer::start().await;
    mock_query(
        &server,
        ResponseTemplate::new(200).set_body_json(json!([
            {
                "document": {
                    "fields": {
                        "dateIn": { "timestampValue": "2010-09-01T00:00:00Z" },
                        "dateOut": { "timestampValue": "2013-06-30T00:00:00Z" },
                        "diploma": { "stringValue": "MSc" },
                        "extra": { "stringValue": "Honors" },
                        "image": { "stringValue": "school.png" },
                        "name": { "stringValue": "EPITA" },
                        "place": { "stringValue": "Paris" },
                        "shortDescription": { "stringValue": "CS" },
                        "website": { "stringValue": "https://example.com" }
                    }
                }
            }
        ])),
    )
    .await;

    let res = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/educations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body[0]["name"], "EPITA");
    assert_eq!(body[0]["extra"], "Honors");
    assert_eq!(body[0]["shortDescription"], "CS");
    assert_eq!(body[0]["dateIn"], "2010-09-01T00:00:00Z");
}

#[tokio::test]
async fn get_skills_sorts_by_level_and_handles_edge_cases() {
    let server = MockServer::start().await;
    mock_query(
        &server,
        ResponseTemplate::new(200).set_body_json(json!([
            {
                "document": {
                    "fields": {
                        "label": { "stringValue": "Backend" },
                        "order": { "integerValue": "1" },
                        "skills": {
                            "arrayValue": {
                                "values": [
                                    {
                                        "mapValue": {
                                            "fields": {
                                                "description": { "stringValue": "Fast" },
                                                "label": { "stringValue": "Go" },
                                                "level": { "integerValue": "60" }
                                            }
                                        }
                                    },
                                    {
                                        "mapValue": {
                                            "fields": {
                                                "label": { "stringValue": "Rust" },
                                                "level": { "doubleValue": 90.0 }
                                            }
                                        }
                                    },
                                    {
                                        "mapValue": {
                                            "fields": {
                                                "label": { "stringValue": "Unranked" },
                                                "level": { "integerValue": "not-a-number" }
                                            }
                                        }
                                    }
                                ]
                            }
                        }
                    }
                }
            },
            {
                "document": {
                    "fields": {
                        "label": { "stringValue": "Empty" },
                        "order": { "integerValue": "2" }
                    }
                }
            }
        ])),
    )
    .await;

    let res = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/skills")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body[0]["skills"][0]["label"], "Rust");
    assert_eq!(body[0]["skills"][1]["label"], "Go");
    assert_eq!(body[0]["skills"][1]["description"], "Fast");
    assert_eq!(body[0]["skills"][2]["label"], "Unranked");
    assert!(body[0]["skills"][2].get("level").is_none());
    assert_eq!(body[1]["label"], "Empty");
    assert_eq!(body[1]["skills"], json!([]));
}

#[tokio::test]
async fn get_works_returns_entries_and_defaults_missing_achievements() {
    let server = MockServer::start().await;
    mock_query(
        &server,
        ResponseTemplate::new(200).set_body_json(json!([
            {
                "document": {
                    "fields": {
                        "achievements": {
                            "arrayValue": {
                                "values": [
                                    {
                                        "mapValue": {
                                            "fields": {
                                                "description": { "stringValue": "Built API" },
                                                "highlights": {
                                                    "arrayValue": {
                                                        "values": [{ "stringValue": "Fast" }]
                                                    }
                                                }
                                            }
                                        }
                                    }
                                ]
                            }
                        },
                        "company": { "stringValue": "Acme" },
                        "dateIn": { "timestampValue": "2020-01-01T00:00:00Z" },
                        "description": { "stringValue": "Role" },
                        "image": { "stringValue": "acme.png" },
                        "place": { "stringValue": "Paris" },
                        "title": { "stringValue": "Engineer" },
                        "website": { "stringValue": "https://acme.example" }
                    }
                }
            },
            {
                "document": {
                    "fields": {
                        "company": { "stringValue": "Beta" },
                        "dateIn": { "timestampValue": "2018-01-01T00:00:00Z" },
                        "dateOut": { "timestampValue": "2019-12-31T00:00:00Z" },
                        "description": { "stringValue": "Past role" },
                        "image": { "stringValue": "beta.png" },
                        "place": { "stringValue": "Lyon" },
                        "title": { "stringValue": "Developer" },
                        "website": { "stringValue": "https://beta.example" }
                    }
                }
            }
        ])),
    )
    .await;

    let res = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/works")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body[0]["company"], "Acme");
    assert_eq!(body[0]["achievements"][0]["highlights"][0], "Fast");
    assert!(body[0].get("dateOut").is_none());
    assert_eq!(body[1]["dateOut"], "2019-12-31T00:00:00Z");
    assert_eq!(body[1]["achievements"], json!([]));
}

#[tokio::test]
async fn returns_404_for_unknown_and_pruned_routes() {
    let server = MockServer::start().await;
    let app = test_app(&server);

    for uri in ["/does-not-exist", "/interests", "/travels"] {
        let res = app
            .clone()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            res.status(),
            StatusCode::NOT_FOUND,
            "expected 404 for {uri}"
        );
    }
}

#[tokio::test]
async fn returns_empty_array_for_run_query_without_documents() {
    let server = MockServer::start().await;
    mock_query(
        &server,
        ResponseTemplate::new(200).set_body_json(json!([
            { "readTime": "2024-01-01T00:00:00Z" }
        ])),
    )
    .await;

    let res = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/educations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body, json!([]));
}

#[tokio::test]
async fn returns_500_on_firestore_error() {
    let server = MockServer::start().await;
    mock_query(
        &server,
        ResponseTemplate::new(503).set_body_string("service unavailable"),
    )
    .await;

    let res = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/educations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert!(
        body["message"]
            .as_str()
            .is_some_and(|msg| msg.contains("503"))
    );
}

#[tokio::test]
async fn returns_500_on_malformed_documents_through_router() {
    let cases = [
        (
            "/educations",
            json!([{ "document": { "fields": {} } }]),
            "missing timestamp field 'dateIn'",
        ),
        (
            "/educations",
            json!([{
                "document": {
                    "fields": {
                        "dateIn": { "timestampValue": "2010-09-01T00:00:00Z" },
                        "dateOut": { "timestampValue": "2013-06-30T00:00:00Z" },
                        "diploma": { "stringValue": "MSc" },
                        "image": { "stringValue": "school.png" }
                    }
                }
            }]),
            "missing string field 'name'",
        ),
        (
            "/skills",
            json!([{
                "document": {
                    "fields": {
                        "label": { "stringValue": "Bad" },
                        "skills": { "arrayValue": { "values": [{ "stringValue": "nope" }] } }
                    }
                }
            }]),
            "expected map value for skill",
        ),
        (
            "/works",
            json!([{
                "document": {
                    "fields": {
                        "achievements": { "arrayValue": { "values": [{ "stringValue": "nope" }] } }
                    }
                }
            }]),
            "expected map value for achievement",
        ),
    ];

    for (uri, payload, expected) in cases {
        let server = MockServer::start().await;
        mock_query(&server, ResponseTemplate::new(200).set_body_json(payload)).await;
        let res = test_app(&server)
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body: Value =
            serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
        assert!(
            body["message"]
                .as_str()
                .is_some_and(|msg| msg.contains(expected)),
            "expected '{expected}' in '{body}'"
        );
    }
}

#[tokio::test]
async fn returns_500_on_invalid_firestore_json() {
    let server = MockServer::start().await;
    mock_query(
        &server,
        ResponseTemplate::new(200).set_body_string("not json"),
    )
    .await;

    let res = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/educations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert!(
        body["message"]
            .as_str()
            .is_some_and(|msg| msg.contains("firestore request failed"))
    );
}

#[tokio::test]
async fn cors_allows_defaults_and_configured_origins() {
    let server = MockServer::start().await;
    mock_query(&server, ResponseTemplate::new(200).set_body_json(json!([]))).await;

    let config = AppConfig::from_lookup(lookup_from(&[
        ("FIRESTORE_EMULATOR_HOST", &server.uri()),
        ("GOOGLE_CLOUD_PROJECT", "test-project"),
        (
            "ALLOWED_ORIGINS",
            "https://web-773406523557.europe-west1.run.app",
        ),
    ]));
    let firestore = FirestoreService::from_config(&config.firestore)
        .await
        .unwrap();
    let app = build_router(firestore, config.allowed_origins, config.cache_ttl);

    for origin in [
        "https://frank.gairal.com",
        "http://localhost:3000",
        "https://web-773406523557.europe-west1.run.app",
    ] {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/works")
                    .header(header::ORIGIN, origin)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            res.headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .and_then(|v| v.to_str().ok()),
            Some(origin)
        );
    }

    let denied = app
        .oneshot(
            Request::builder()
                .uri("/works")
                .header(header::ORIGIN, "https://evil.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(
        denied
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
}

#[tokio::test]
async fn caches_responses_and_sets_cache_control_header() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(
            "/v1/projects/test-project/databases/(default)/documents:runQuery",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let app = test_app_with_ttl(&server, Duration::from_secs(300));

    let first = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/works")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(
        first
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("public, max-age=300")
    );
    let first_body = to_bytes(first.into_body(), usize::MAX).await.unwrap();

    let second = app
        .oneshot(
            Request::builder()
                .uri("/works")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(second.status(), StatusCode::OK);
    assert_eq!(
        second
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("public, max-age=300")
    );
    let second_body = to_bytes(second.into_body(), usize::MAX).await.unwrap();
    assert_eq!(first_body, second_body);
}

#[tokio::test]
async fn cache_expires_after_ttl() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(
            "/v1/projects/test-project/databases/(default)/documents:runQuery",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(2)
        .mount(&server)
        .await;

    let app = test_app_with_ttl(&server, Duration::from_millis(20));

    let first = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/skills")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(first.status(), StatusCode::OK);

    tokio::time::sleep(Duration::from_millis(35)).await;

    let second = app
        .oneshot(
            Request::builder()
                .uri("/skills")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(second.status(), StatusCode::OK);
}

#[tokio::test]
async fn zero_ttl_bypasses_cache_and_sets_no_store() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(
            "/v1/projects/test-project/databases/(default)/documents:runQuery",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(2)
        .mount(&server)
        .await;

    let app = test_app_with_ttl(&server, Duration::ZERO);

    for _ in 0..2 {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/educations")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get(header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-store")
        );
    }
}

#[tokio::test]
async fn errors_are_not_cached() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(
            "/v1/projects/test-project/databases/(default)/documents:runQuery",
        ))
        .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/v1/projects/test-project/databases/(default)/documents:runQuery",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let app = test_app_with_ttl(&server, Duration::from_secs(300));

    let first = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/works")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(first.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(first.headers().get(header::CACHE_CONTROL).is_none());

    let second = app
        .oneshot(
            Request::builder()
                .uri("/works")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(second.status(), StatusCode::OK);
}
