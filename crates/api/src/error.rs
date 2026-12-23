use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use frank_types::ErrorResponse;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("authentication error: {0}")]
    Auth(String),
    #[error("firestore request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("firestore error ({status}): {body}")]
    Firestore { status: u16, body: String },
    #[error("invalid firestore document: {0}")]
    Decode(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let message = self.to_string();
        tracing::error!(error = %message, "request failed");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse { message }),
        )
            .into_response()
    }
}
