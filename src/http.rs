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

#[derive(Default, Deserialize)]
pub struct MappingViewParams {
    run: Option<i64>,
}

#[derive(Default, Deserialize)]
pub struct CategoryViewParams {
    run: Option<i64>,
    page: Option<String>,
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
    Query(params): Query<MappingViewParams>,
) -> Result<Json<WordResponse>, AppError> {
    if word.trim().is_empty() {
        return Err(AppError::BadRequest("A word is required.".to_owned()));
    }
    Ok(Json(state.database.word_for_run(word, params.run).await?))
}

pub async fn sense(
    State(state): State<AppState>,
    Path(sense_id): Path<String>,
    Query(params): Query<MappingViewParams>,
) -> Result<Json<SenseResponse>, AppError> {
    if sense_id.trim().is_empty() {
        return Err(AppError::BadRequest("A sense ID is required.".to_owned()));
    }
    Ok(Json(
        state.database.sense_for_run(sense_id, params.run).await?,
    ))
}

pub async fn category(
    State(state): State<AppState>,
    Path(category_id): Path<String>,
    Query(params): Query<CategoryViewParams>,
) -> Result<Json<CategoryResponse>, AppError> {
    if category_id.trim().is_empty() {
        return Err(AppError::BadRequest(
            "A category ID is required.".to_owned(),
        ));
    }
    let page = match params.page {
        Some(value) => value
            .parse::<usize>()
            .ok()
            .filter(|page| *page > 0)
            .ok_or_else(|| {
                AppError::BadRequest("Category page must be a positive integer.".to_owned())
            })?,
        None => 1,
    };
    Ok(Json(
        state
            .database
            .category_for_run_page(category_id, params.run, page)
            .await?,
    ))
}
