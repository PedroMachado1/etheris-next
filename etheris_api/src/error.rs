use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use etheris_database::{common::ConcurrencyConflictError, session_service::SessionError};
use serde::Serialize;

#[derive(Debug, Clone)]
pub enum ApiError {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    Internal(String),
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: &'a str,
    code: &'static str,
}

impl ApiError {
    pub fn status_and_code(&self) -> (StatusCode, &'static str, &str) {
        match self {
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, "bad_request", msg.as_str()),
            Self::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, "unauthorized", msg.as_str()),
            Self::Forbidden(msg) => (StatusCode::FORBIDDEN, "forbidden", msg.as_str()),
            Self::NotFound(msg) => (StatusCode::NOT_FOUND, "not_found", msg.as_str()),
            Self::Conflict(msg) => (StatusCode::CONFLICT, "conflict", msg.as_str()),
            Self::Internal(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                msg.as_str(),
            ),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, msg) = self.status_and_code();
        (status, Json(ErrorBody { error: msg, code })).into_response()
    }
}

pub fn map_db_error(err: anyhow::Error) -> ApiError {
    if err.downcast_ref::<ConcurrencyConflictError>().is_some() {
        return ApiError::Conflict(
            "Conflito de atualização simultânea (ex.: ação recente no Discord). Recarregue os dados e tente novamente.".to_string(),
        );
    }

    tracing::error!(error = %err, "Database operation failed");
    ApiError::Internal("Erro interno ao acessar o banco de dados.".to_string())
}

pub fn map_session_error(err: SessionError) -> ApiError {
    match err {
        SessionError::Conflict(msg) => ApiError::Conflict(format!(
            "Conflito de atualização simultânea (ex.: ação recente no Discord). {msg}"
        )),
        SessionError::CharacterNotFound => ApiError::NotFound(
            "Nenhum personagem vivo encontrado para esta conta. Crie um personagem primeiro."
                .to_string(),
        ),
        SessionError::NotFound(msg) => ApiError::NotFound(msg),
        SessionError::Forbidden(msg) => ApiError::Forbidden(msg),
        SessionError::Database(msg) => {
            tracing::error!(error = %msg, "Session service database failure");
            ApiError::Internal("Erro interno ao acessar o banco de dados.".to_string())
        }
        other => ApiError::BadRequest(other.to_string()),
    }
}
