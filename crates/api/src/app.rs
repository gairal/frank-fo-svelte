use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderName, HeaderValue, Method, header};
use axum::routing::get;
use axum::{Json, Router};
use frank_types::{Education, SkillByCategory, Work};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::cache::TtlCache;
use crate::error::ApiError;
use crate::firestore::FirestoreService;

#[derive(Clone)]
struct AppState {
    cache_control: HeaderValue,
    educations: TtlCache<Vec<Education>>,
    firestore: FirestoreService,
    skills: TtlCache<Vec<SkillByCategory>>,
    works: TtlCache<Vec<Work>>,
}

/// Builds the Axum router with CORS origins, response caching, endpoints, and HTTP tracing.
pub fn build_router(
    firestore: FirestoreService,
    allowed_origins: Vec<String>,
    cache_ttl: Duration,
) -> Router {
    let cors = CorsLayer::new()
        .allow_methods([Method::GET])
        .allow_origin(AllowOrigin::predicate(move |origin, _| {
            origin.to_str().is_ok_and(|value| {
                value.contains("gairal.")
                    || value == "http://localhost:3000"
                    || allowed_origins.iter().any(|allowed| allowed == value)
            })
        }));

    let cache_control = if cache_ttl.as_secs() > 0 {
        HeaderValue::from_str(&format!("public, max-age={}", cache_ttl.as_secs()))
            .unwrap_or_else(|_| HeaderValue::from_static("no-store"))
    } else {
        HeaderValue::from_static("no-store")
    };

    let state = AppState {
        cache_control,
        educations: TtlCache::new(cache_ttl),
        firestore,
        skills: TtlCache::new(cache_ttl),
        works: TtlCache::new(cache_ttl),
    };

    Router::new()
        .route("/educations", get(get_educations))
        .route("/skills", get(get_skills))
        .route("/works", get(get_works))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn get_educations(
    State(state): State<AppState>,
) -> Result<([(HeaderName, HeaderValue); 1], Json<Vec<Education>>), ApiError> {
    let items = state
        .educations
        .get_or_try_init(|| state.firestore.get_educations())
        .await?;
    Ok(([(header::CACHE_CONTROL, state.cache_control)], Json(items)))
}

async fn get_skills(
    State(state): State<AppState>,
) -> Result<([(HeaderName, HeaderValue); 1], Json<Vec<SkillByCategory>>), ApiError> {
    let items = state
        .skills
        .get_or_try_init(|| state.firestore.get_skills())
        .await?;
    Ok(([(header::CACHE_CONTROL, state.cache_control)], Json(items)))
}

async fn get_works(
    State(state): State<AppState>,
) -> Result<([(HeaderName, HeaderValue); 1], Json<Vec<Work>>), ApiError> {
    let items = state
        .works
        .get_or_try_init(|| state.firestore.get_works())
        .await?;
    Ok(([(header::CACHE_CONTROL, state.cache_control)], Json(items)))
}
