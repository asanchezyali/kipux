use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// Central error type that implements `IntoResponse` (SDD rule #9).
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
    #[error("forbidden")]
    Forbidden,
    #[error("not found")]
    NotFound,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Forbidden => (
                StatusCode::FORBIDDEN,
                "403 · No tienes acceso a este proyecto",
            )
                .into_response(),
            AppError::NotFound => (StatusCode::NOT_FOUND, "404 · No encontrado").into_response(),
            other => {
                tracing::error!("request error: {:?}", other);
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response()
            }
        }
    }
}
