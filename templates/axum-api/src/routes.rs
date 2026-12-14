use axum::{routing::get, Router};

pub fn router() -> Router {
    Router::new()
        .merge(crate::features::router())
        .route("/health", get(health))
        .route("/slug/{title}", get(slug))
}

async fn slug(
    axum::extract::Path(title): axum::extract::Path<String>,
) -> Result<String, axum::http::StatusCode> {
    crate::slug::from_title(&title).ok_or(axum::http::StatusCode::BAD_REQUEST)
}

async fn health() -> &'static str {
    "ok"
}

#[tokio::test]
async fn reports_health() {
    assert_eq!(health().await, "ok");
}
