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

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use serde_json::Value;

    use super::*;

    async fn assert_error_response(error: ApiError, expected_substr: &str) {
        let response = error.into_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert!(
            body["message"]
                .as_str()
                .is_some_and(|msg| msg.contains(expected_substr))
        );
    }

    #[tokio::test]
    async fn into_response_formats_api_errors() {
        assert_error_response(ApiError::Auth("bad token".to_owned()), "bad token").await;
        assert_error_response(
            ApiError::Decode("missing field".to_owned()),
            "missing field",
        )
        .await;
        assert_error_response(
            ApiError::Firestore {
                status: 503,
                body: "unavailable".to_owned(),
            },
            "503",
        )
        .await;
    }
}
