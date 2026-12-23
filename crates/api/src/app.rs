use axum::extract::State;
use axum::http::Method;
use axum::routing::get;
use axum::{Json, Router};
use frank_types::{Education, Interest, SkillByCategory, Travel, Work};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::error::ApiError;
use crate::firestore::FirestoreService;

/// Parses a comma-, semicolon-, or whitespace-separated list of CORS origins.
#[must_use]
pub fn parse_allowed_origins(raw: &str) -> Vec<String> {
    raw.split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Builds the Axum router with default CORS origins, endpoints, and HTTP tracing.
pub fn build_router(firestore: FirestoreService) -> Router {
    build_router_with_origins(firestore, Vec::new())
}

/// Builds the Axum router with additional allowed CORS origins, endpoints, and HTTP tracing.
pub fn build_router_with_origins(
    firestore: FirestoreService,
    allowed_origins: Vec<String>,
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

    Router::new()
        .route("/educations", get(get_educations))
        .route("/interests", get(get_interests))
        .route("/skills", get(get_skills))
        .route("/travels", get(get_travels))
        .route("/works", get(get_works))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(firestore)
}

async fn get_educations(
    State(firestore): State<FirestoreService>,
) -> Result<Json<Vec<Education>>, ApiError> {
    Ok(Json(firestore.get_educations().await?))
}

async fn get_interests(
    State(firestore): State<FirestoreService>,
) -> Result<Json<Vec<Interest>>, ApiError> {
    Ok(Json(firestore.get_interests().await?))
}

async fn get_skills(
    State(firestore): State<FirestoreService>,
) -> Result<Json<Vec<SkillByCategory>>, ApiError> {
    Ok(Json(firestore.get_skills().await?))
}

async fn get_travels(
    State(firestore): State<FirestoreService>,
) -> Result<Json<Vec<Travel>>, ApiError> {
    Ok(Json(firestore.get_travels().await?))
}

async fn get_works(State(firestore): State<FirestoreService>) -> Result<Json<Vec<Work>>, ApiError> {
    Ok(Json(firestore.get_works().await?))
}
