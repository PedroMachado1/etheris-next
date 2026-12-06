pub mod autofarm;
pub mod bestiary;
pub mod equipment;
pub mod idle;
pub mod overview;
pub mod rankings;

use axum::{http::StatusCode, response::IntoResponse, Json};
use etheris_database::{character_model::CharacterModel, EtherisDatabase};
use serde::Serialize;

use crate::error::{map_db_error, ApiError};

#[derive(Serialize)]
struct HealthResponse<'a> {
    status: &'a str,
    service: &'a str,
}

pub async fn api_health() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(HealthResponse {
            status: "ok",
            service: "etheris_api",
        }),
    )
}

pub async fn api_not_found() -> ApiError {
    ApiError::NotFound("Endpoint da API não encontrado.".to_string())
}

pub async fn require_alive_character(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<CharacterModel, ApiError> {
    db.characters()
        .get_by_user(user_id)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| {
            ApiError::NotFound(
                "Nenhum personagem vivo encontrado para esta conta. Use /registrar no Discord primeiro.".to_string(),
            )
        })
}
