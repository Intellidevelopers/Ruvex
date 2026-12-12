use crate::DB_ERROR;
use crate::{security, ApiResult};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use mongodb::bson::{doc, DateTime, Document};
use ruvex_registry_server::mongo::MongoStore;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    name: String,
    description: String,
    language: String,
    category: String,
    tags: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    reason: String,
}

fn valid_metadata(input: &Metadata) -> bool {
    !input.name.trim().is_empty()
        && input.name.len() <= 200
        && !input.description.trim().is_empty()
        && input.description.len() <= 4000
        && !input.language.trim().is_empty()
        && input.language.len() <= 100
        && valid_label(&input.category)
        && input.tags.len() <= 20
        && input.tags.iter().all(|tag| valid_label(tag))
        && {
            let mut tags = input.tags.clone();
            tags.sort();
            tags.dedup();
            tags.len() == input.tags.len()
        }
}
fn valid_label(value: &str) -> bool {
    value.len() <= 40 && ruvex_core::paths::slug(value).is_ok()
}

pub async fn update(
    State(pool): State<MongoStore>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Json(input): Json<Metadata>,
) -> ApiResult<serde_json::Value> {
    let user = security::authenticate(&pool, &headers).await?;
    if ruvex_core::paths::slug(&slug).is_err() || !valid_metadata(&input) {
        return Err((StatusCode::BAD_REQUEST, "invalid template metadata"));
    }
    let collection = pool.database.collection::<Document>("templates");
    let result = collection.update_one(doc! {"slug": &slug, "owner_id": user},
        doc! {"$set": {"name": input.name, "description": input.description, "language": input.language, "category": input.category, "tags": input.tags, "updated_at": DateTime::now()}}).await.map_err(|_| DB_ERROR)?;
    if result.matched_count == 0 {
        let exists = collection
            .find_one(doc! {"slug": &slug})
            .projection(doc! {"_id": 1})
            .await
            .map_err(|_| DB_ERROR)?
            .is_some();
        return Err(if exists {
            (StatusCode::FORBIDDEN, "not the template owner")
        } else {
            (StatusCode::NOT_FOUND, "template not found")
        });
    }
    Ok(Json(serde_json::json!({"updated":slug})))
}
pub async fn categories(State(pool): State<MongoStore>) -> ApiResult<Vec<String>> {
    let mut cursor = pool
        .database
        .collection::<Document>("templates")
        .aggregate([
            doc! {"$match": {"visibility": "visible"}},
            doc! {"$group": {"_id": "$category"}},
            doc! {"$sort": {"_id": 1}},
            doc! {"$limit": 100},
        ])
        .await
        .map_err(|_| DB_ERROR)?;
    let mut result = Vec::new();
    while cursor.advance().await.map_err(|_| DB_ERROR)? {
        let row = cursor.deserialize_current().map_err(|_| DB_ERROR)?;
        result.push(row.get_str("_id").map_err(|_| DB_ERROR)?.to_owned());
    }
    Ok(Json(result))
}
pub async fn report(
    State(pool): State<MongoStore>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Json(input): Json<Report>,
) -> ApiResult<serde_json::Value> {
    // Authentication prevents anonymous spam and avoids retaining reporter IP addresses.
    let reporter = security::authenticate(&pool, &headers).await?;
    let reason = input.reason.trim();
    if ruvex_core::paths::slug(&slug).is_err() || !(10..=2000).contains(&reason.len()) {
        return Err((StatusCode::BAD_REQUEST, "invalid report"));
    }
    let exists = pool
        .database
        .collection::<Document>("templates")
        .find_one(doc! {"slug": &slug, "visibility": "visible"})
        .projection(doc! {"_id": 1})
        .await
        .map_err(|_| DB_ERROR)?
        .is_some();
    if !exists {
        return Err((StatusCode::NOT_FOUND, "template not found"));
    }
    pool.database
        .collection::<Document>("reports")
        .insert_one(doc! {
            "_id": Uuid::new_v4().to_string(), "template_slug": slug, "reporter_id": reporter,
            "reason": reason, "status": "open", "created_at": DateTime::now()
        })
        .await
        .map_err(|_| DB_ERROR)?;
    Ok(Json(serde_json::json!({"reported":true})))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_validation_limits_labels_and_duplicates() {
        let mut input = Metadata {
            name: "name".into(),
            description: "description".into(),
            language: "Rust".into(),
            category: "cli".into(),
            tags: vec!["rust".into()],
        };
        assert!(valid_metadata(&input));
        input.tags.push("rust".into());
        assert!(!valid_metadata(&input));
        input.tags = vec!["../invalid".into()];
        assert!(!valid_metadata(&input));
    }
}
