use axum::extract::State;
use axum::http::Method;
use axum::routing::get;
use axum::{Json, Router};
use frank_types::{Education, SkillByCategory, Work};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::error::ApiError;
use crate::firestore::FirestoreService;

/// Builds the Axum router with CORS origins, endpoints, and HTTP tracing.
pub fn build_router(firestore: FirestoreService, allowed_origins: Vec<String>) -> Router {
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
        .route("/skills", get(get_skills))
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

async fn get_skills(
    State(firestore): State<FirestoreService>,
) -> Result<Json<Vec<SkillByCategory>>, ApiError> {
    Ok(Json(firestore.get_skills().await?))
}

async fn get_works(State(firestore): State<FirestoreService>) -> Result<Json<Vec<Work>>, ApiError> {
    Ok(Json(firestore.get_works().await?))
}
