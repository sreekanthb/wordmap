use crate::{
    db::Database,
    domain::{CategoryResponse, SearchResponse, SenseResponse, WordResponse},
    error::AppError,
};
use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct AppState {
    pub database: Database,
}

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
}

#[derive(Deserialize)]
pub struct SearchParams {
    #[serde(default)]
    q: String,
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

pub async fn search(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Result<Json<SearchResponse>, AppError> {
    Ok(Json(state.database.search(params.q).await?))
}

pub async fn word(
    State(state): State<AppState>,
    Path(word): Path<String>,
) -> Result<Json<WordResponse>, AppError> {
    if word.trim().is_empty() {
        return Err(AppError::BadRequest("A word is required.".to_owned()));
    }
    Ok(Json(state.database.word(word).await?))
}

pub async fn sense(
    State(state): State<AppState>,
    Path(sense_id): Path<String>,
) -> Result<Json<SenseResponse>, AppError> {
    if sense_id.trim().is_empty() {
        return Err(AppError::BadRequest("A sense ID is required.".to_owned()));
    }
    Ok(Json(state.database.sense(sense_id).await?))
}

pub async fn category(
    State(state): State<AppState>,
    Path(category_id): Path<String>,
) -> Result<Json<CategoryResponse>, AppError> {
    if category_id.trim().is_empty() {
        return Err(AppError::BadRequest(
            "A category ID is required.".to_owned(),
        ));
    }
    Ok(Json(state.database.category(category_id).await?))
}
