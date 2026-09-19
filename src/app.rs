use crate::{
    db::Database,
    http::{self, AppState},
};
use axum::{Router, routing::get};
use std::path::Path;
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

pub fn router(database: Database, web_directory: impl AsRef<Path>) -> Router {
    let web_directory = web_directory.as_ref().to_path_buf();
    let index_file = web_directory.join("index.html");
    let static_files = ServeDir::new(web_directory).fallback(ServeFile::new(index_file));
    let state = AppState { database };

    let api = Router::new()
        .route("/health", get(http::health))
        .route("/search", get(http::search))
        .route("/word/{word}", get(http::word))
        .route("/sense/{sense_id}", get(http::sense))
        .route("/category/{category_id}", get(http::category))
        .with_state(state);

    Router::new()
        .nest("/api", api)
        .fallback_service(static_files)
        .layer(TraceLayer::new_for_http())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use std::sync::atomic::{AtomicU64, Ordering};
    use tower::ServiceExt;

    static NEXT_DATABASE: AtomicU64 = AtomicU64::new(1);

    async fn test_app() -> Router {
        let id = NEXT_DATABASE.fetch_add(1, Ordering::Relaxed);
        let database = Database::new(std::env::temp_dir().join(format!(
            "wordmap-api-test-{}-{id}.sqlite3",
            std::process::id()
        )));
        database.initialize().await.expect("initialize fixtures");
        router(database, env!("CARGO_MANIFEST_DIR").to_owned() + "/web")
    }

    #[tokio::test]
    async fn health_and_search_endpoints_return_json() {
        let app = test_app().await;
        let health = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);

        let search = app
            .oneshot(
                Request::builder()
                    .uri("/api/search?q=ang")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(search.status(), StatusCode::OK);
        let body = to_bytes(search.into_body(), 64 * 1024).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("\"word\":\"anger\""));
    }

    #[tokio::test]
    async fn direct_word_routes_fall_back_to_the_application_shell() {
        let app = test_app().await;
        for uri in [
            "/",
            "/word/anger",
            "/word/bank?sense=fixture%3Abank%3Afinancial",
            "/category/emotion",
        ] {
            let response = app
                .clone()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK, "route {uri}");
            let content_type = response
                .headers()
                .get("content-type")
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default();
            assert!(content_type.starts_with("text/html"), "route {uri}");
        }
    }

    #[tokio::test]
    async fn unknown_words_return_structured_not_found_errors() {
        let response = test_app()
            .await
            .oneshot(
                Request::builder()
                    .uri("/api/word/not-a-fixture")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("\"code\":\"word_not_found\""));
    }

    #[tokio::test]
    async fn unknown_mapping_preview_run_returns_bad_request() {
        let response = test_app()
            .await
            .oneshot(
                Request::builder()
                    .uri("/api/sense/fixture%3Aanger%3Aemotion?run=999")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("Semantic mapping run 999 does not exist"));
    }

    #[tokio::test]
    async fn sense_endpoint_includes_complete_neighbor_meanings() {
        let response = test_app()
            .await
            .oneshot(
                Request::builder()
                    .uri("/api/sense/fixture%3Aanger%3Aemotion")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let sense: crate::domain::SenseResponse = serde_json::from_slice(&body).unwrap();
        let intensity = sense
            .directions
            .iter()
            .find(|direction| direction.id == "intensity")
            .expect("intensity direction");
        assert_eq!(intensity.higher[0].word, "fury");
        assert_eq!(intensity.higher[0].gloss, "wild or violent anger");
    }

    #[tokio::test]
    async fn category_endpoint_returns_members_and_structured_not_found() {
        let app = test_app().await;
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/category/emotion?limit=9999")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let category: crate::domain::CategoryResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(category.category.id, "emotion");
        assert_eq!(category.total, 9);
        assert_eq!(category.limit, 100);
        assert_eq!(category.page, 1);
        assert_eq!(category.words.len(), 9);

        for uri in [
            "/api/category/emotion?page=0",
            "/api/category/emotion?page=2",
            "/api/category/emotion?page=abc",
        ] {
            let response = app
                .clone()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "route {uri}");
            let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
            let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(body["error"]["code"], "bad_request");
        }

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/category/not-a-category")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["error"]["code"], "category_not_found");
    }
}
