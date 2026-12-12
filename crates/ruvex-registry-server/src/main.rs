mod artifact;
mod catalog;
mod publishing;
mod security;

use anyhow::Context;
use axum::{
    extract::{DefaultBodyLimit, Path, Query, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
    Json, Router,
};
use mongodb::bson::{doc, Regex};
use ruvex_registry_server::mongo::MongoStore;
use serde::{Deserialize, Serialize};
const DB_ERROR: (StatusCode, &str) = (StatusCode::SERVICE_UNAVAILABLE, "database unavailable");

#[derive(Serialize, Deserialize)]
struct Template {
    slug: String,
    name: String,
    description: String,
    language: String,
    version: String,
    source_url: String,
    category: String,
    tags: Vec<String>,
    maintainer: Option<String>,
}
#[derive(Deserialize)]
struct Pagination {
    limit: Option<i64>,
    offset: Option<i64>,
    q: Option<String>,
    category: Option<String>,
    tag: Option<String>,
}
type ApiResult<T> = Result<Json<T>, (StatusCode, &'static str)>;

async fn health(State(pool): State<MongoStore>) -> ApiResult<serde_json::Value> {
    pool.database
        .run_command(doc! {"ping": 1})
        .await
        .map_err(|_| DB_ERROR)?;
    Ok(Json(serde_json::json!({"status":"ok"})))
}
async fn list(
    State(pool): State<MongoStore>,
    Query(p): Query<Pagination>,
) -> ApiResult<Vec<Template>> {
    let limit = p.limit.unwrap_or(20).clamp(1, 100);
    let offset = p.offset.unwrap_or(0).clamp(0, 100_000);
    let q = p.q.unwrap_or_default();
    if q.len() > 200 {
        return Err((StatusCode::BAD_REQUEST, "query too long"));
    }
    if p.category.as_ref().is_some_and(|s| s.len() > 40)
        || p.tag.as_ref().is_some_and(|s| s.len() > 40)
    {
        return Err((StatusCode::BAD_REQUEST, "invalid filter"));
    }

    let mut filter = doc! {"visibility": "visible"};
    if let Some(category) = p.category {
        filter.insert("category", category);
    }
    if let Some(tag) = p.tag {
        filter.insert("tags", tag);
    }
    if !q.is_empty() {
        let pattern = Regex {
            pattern: regex::escape(&q),
            options: "i".into(),
        };
        let clauses: Vec<_> = ["slug", "name", "description", "language"]
            .into_iter()
            .map(|field| {
                let mut clause = mongodb::bson::Document::new();
                clause.insert(field, pattern.clone());
                clause
            })
            .collect();
        filter.insert("$or", clauses);
    }
    let mut cursor = pool
        .database
        .collection::<Template>("templates")
        .find(filter)
        .sort(doc! {"slug": 1})
        .limit(limit)
        .skip(offset as u64)
        .projection(doc! {"versions": 0, "moderation": 0})
        .await
        .map_err(|_| DB_ERROR)?;
    let mut rows = Vec::new();
    while cursor.advance().await.map_err(|_| DB_ERROR)? {
        rows.push(cursor.deserialize_current().map_err(|_| DB_ERROR)?);
    }
    Ok(Json(rows))
}
async fn detail(State(pool): State<MongoStore>, Path(slug): Path<String>) -> ApiResult<Template> {
    if slug.len() > 80 {
        return Err((StatusCode::BAD_REQUEST, "invalid slug"));
    }
    let row = pool
        .database
        .collection::<Template>("templates")
        .find_one(doc! {"slug": slug, "visibility": "visible"})
        .projection(doc! {"versions": 0, "moderation": 0})
        .await
        .map_err(|_| DB_ERROR)?
        .ok_or((StatusCode::NOT_FOUND, "template not found"))?;
    Ok(Json(row))
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let pool = MongoStore::from_env().await?;
    pool.ensure_indexes().await?;
    let bind = std::env::var("RUVEX_REGISTRY_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let trusted_proxies: Vec<std::net::IpAddr> = match std::env::var("RUVEX_TRUSTED_PROXIES") {
        Ok(value) if !value.trim().is_empty() => value
            .split(',')
            .map(|s| {
                s.trim()
                    .parse()
                    .context("RUVEX_TRUSTED_PROXIES must contain comma-separated IP addresses")
            })
            .collect::<anyhow::Result<_>>()?,
        _ => Vec::new(),
    };
    let router = Router::new()
        .route("/api/v1/health", get(health))
        .route(
            "/api/v1/openapi.yaml",
            get(|| async {
                (
                    [(axum::http::header::CONTENT_TYPE, "application/yaml")],
                    include_str!(env!("RUVEX_OPENAPI_PATH")),
                )
            }),
        )
        .route("/api/v1/templates", get(list).post(publishing::publish))
        .route("/api/v1/search", get(list))
        .route("/api/v1/templates/{slug}", get(detail).put(catalog::update))
        .route("/api/v1/templates/{slug}/report", post(catalog::report))
        .route("/api/v1/categories", get(catalog::categories))
        .route(
            "/api/v1/templates/{slug}/versions",
            get(publishing::versions).post(publishing::publish_version),
        )
        .route("/api/v1/auth/register", post(publishing::register))
        .route("/api/v1/auth/login", post(publishing::login))
        .route("/api/v1/auth/logout", post(publishing::logout))
        .layer(DefaultBodyLimit::max(32 * 1024))
        .layer(middleware::from_fn_with_state(
            security::RateState {
                pool: pool.clone(),
                trusted_proxies: std::sync::Arc::new(trusted_proxies),
            },
            security::rate_limit,
        ))
        .with_state(pool);
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .context("cannot bind registry")?;
    tracing::info!(address = %bind, "registry listening");
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}
