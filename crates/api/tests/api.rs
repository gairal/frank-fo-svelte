use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use frank_api::app::{build_router, build_router_with_origins, parse_allowed_origins};
use frank_api::firestore::FirestoreService;
use serde_json::{Value, json};
use tower::ServiceExt;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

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
    let firestore = FirestoreService::with_base_url(format!("{}/v1", server.uri()), "test-project");
    build_router(firestore)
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
async fn get_interests_returns_entries() {
    let server = MockServer::start().await;
    mock_query(
        &server,
        ResponseTemplate::new(200).set_body_json(json!([
            {
                "document": {
                    "fields": {
                        "label": { "stringValue": "Rust" },
                        "order": { "integerValue": "1" }
                    }
                }
            },
            {
                "document": {
                    "fields": {
                        "description": { "stringValue": "Systems" },
                        "label": { "stringValue": "Linux" },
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
                .uri("/interests")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body[0], json!({ "label": "Rust" }));
    assert_eq!(
        body[1],
        json!({ "label": "Linux", "description": "Systems" })
    );
}

#[tokio::test]
async fn get_skills_sorts_by_level_descending() {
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
                                                "label": { "stringValue": "Unranked" }
                                            }
                                        }
                                    }
                                ]
                            }
                        }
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
    assert_eq!(body[0]["skills"][2]["label"], "Unranked");
}

#[tokio::test]
async fn get_travels_returns_coordinates() {
    let server = MockServer::start().await;
    mock_query(
        &server,
        ResponseTemplate::new(200).set_body_json(json!([
            {
                "document": {
                    "fields": {
                        "coordinates": {
                            "geoPointValue": {
                                "latitude": 48.8566,
                                "longitude": 2.3522
                            }
                        },
                        "order": { "integerValue": "1" },
                        "place": { "stringValue": "Paris" }
                    }
                }
            }
        ])),
    )
    .await;

    let res = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/travels")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body[0]["place"], "Paris");
    assert_eq!(body[0]["coordinates"]["latitude"], 48.8566);
    assert_eq!(body[0]["coordinates"]["longitude"], 2.3522);
}

#[tokio::test]
async fn get_works_returns_entries() {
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
                        "achievements": {
                            "arrayValue": {
                                "values": [
                                    {
                                        "mapValue": {
                                            "fields": {
                                                "description": { "stringValue": "Shipped v1" }
                                            }
                                        }
                                    }
                                ]
                            }
                        },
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
    assert!(body[1]["achievements"][0].get("highlights").is_none());
}

#[tokio::test]
async fn returns_404_for_unknown_route() {
    let server = MockServer::start().await;
    let res = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/does-not-exist")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::NOT_FOUND);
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
                .uri("/interests")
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
async fn returns_500_on_malformed_firestore_document() {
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
                        "image": { "stringValue": "school.png" }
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

    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body: Value =
        serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert!(
        body["message"]
            .as_str()
            .is_some_and(|msg| msg.contains("missing string field 'name'"))
    );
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
async fn cors_allows_gairal_and_localhost_origins() {
    let server = MockServer::start().await;
    mock_query(&server, ResponseTemplate::new(200).set_body_json(json!([]))).await;

    let allowed = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/works")
                .header(header::ORIGIN, "https://frank.gairal.com")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        allowed
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some("https://frank.gairal.com")
    );

    let localhost = test_app(&server)
        .oneshot(
            Request::builder()
                .uri("/works")
                .header(header::ORIGIN, "http://localhost:3000")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        localhost
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some("http://localhost:3000")
    );

    let denied = test_app(&server)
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
async fn cors_allows_configured_allowed_origins() {
    let server = MockServer::start().await;
    mock_query(&server, ResponseTemplate::new(200).set_body_json(json!([]))).await;

    let origins = parse_allowed_origins(
        "https://web-773406523557.europe-west1.run.app, https://preview.example ;  ",
    );
    let firestore = FirestoreService::with_base_url(format!("{}/v1", server.uri()), "test-project");
    let app = build_router_with_origins(firestore, origins);

    let allowed = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/works")
                .header(
                    header::ORIGIN,
                    "https://web-773406523557.europe-west1.run.app",
                )
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        allowed
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some("https://web-773406523557.europe-west1.run.app")
    );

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
