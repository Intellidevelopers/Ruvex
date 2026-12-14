use super::preview::{Preview, Query};
use axum::{extract, http::StatusCode, routing::get, Json, Router};

pub(super) fn router() -> Router {
    Router::new().route("/preview", get(preview))
}

async fn preview(extract::Query(query): extract::Query<Query>) -> Result<Json<Preview>, StatusCode> {
    query.preview().map(Json).ok_or(StatusCode::BAD_REQUEST)
}
