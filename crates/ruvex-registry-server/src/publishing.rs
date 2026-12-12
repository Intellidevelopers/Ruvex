use crate::DB_ERROR;
use crate::{security, ApiResult};
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use mongodb::bson::{doc, DateTime, Document};
use ruvex_registry_server::mongo::{duplicate_key, MongoStore};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credentials {
    username: String,
    password: String,
}
#[derive(Serialize)]
pub struct Session {
    token: String,
    expires_in_seconds: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Publication {
    slug: String,
    name: String,
    description: String,
    language: String,
    version: String,
    source_url: String,
    checksum: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Version {
    version: String,
    source_url: String,
    checksum: String,
}
#[derive(Serialize, Deserialize)]
pub struct PublishedVersion {
    version: String,
    source_url: String,
    checksum: String,
}

fn valid_username(name: &str) -> bool {
    (3..=32).contains(&name.len()) && ruvex_core::paths::slug(name).is_ok()
}
fn valid_version(version: &str, url: &str, checksum: &str) -> bool {
    version.len() <= 100
        && url.len() <= 2048
        && semver::Version::parse(version).is_ok()
        && ruvex_core::paths::registry_url(url).is_ok_and(|u| u.scheme() == "https")
        && checksum.len() == 64
        && checksum
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
pub async fn register(
    State(pool): State<MongoStore>,
    Json(input): Json<Credentials>,
) -> ApiResult<serde_json::Value> {
    if !valid_username(&input.username) || !(12..=128).contains(&input.password.len()) {
        return Err((
            StatusCode::BAD_REQUEST,
            "invalid username or password length",
        ));
    }
    let hash = tokio::task::spawn_blocking(move || security::hash_password(&input.password))
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "password processing failed",
            )
        })?
        .map_err(|_| (StatusCode::BAD_REQUEST, "invalid password"))?;
    match pool.database.collection::<Document>("users").insert_one(doc! {"_id": Uuid::new_v4().to_string(), "username": input.username, "password_hash": hash}).await {
        Ok(_) => Ok(Json(serde_json::json!({"registered": true}))),
        Err(error) if duplicate_key(&error) => Err((StatusCode::CONFLICT, "username unavailable")),
        Err(_) => Err(DB_ERROR),
    }
}

pub async fn login(
    State(pool): State<MongoStore>,
    Json(input): Json<Credentials>,
) -> ApiResult<Session> {
    if !valid_username(&input.username) || input.password.len() > 128 {
        return Err((StatusCode::UNAUTHORIZED, "invalid credentials"));
    }
    let row = pool
        .database
        .collection::<Document>("users")
        .find_one(doc! {"username": input.username})
        .await
        .map_err(|_| DB_ERROR)?;
    let user = row
        .as_ref()
        .and_then(|row| row.get_str("_id").ok())
        .map(str::to_owned);
    let hash = row
        .as_ref()
        .and_then(|row| row.get_str("password_hash").ok())
        .map(str::to_owned);
    let valid = tokio::task::spawn_blocking(move || {
        // Run a password verification even for unknown users to reduce username timing leaks.
        static DUMMY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        let hash = hash.unwrap_or_else(|| {
            DUMMY
                .get_or_init(|| {
                    security::hash_password("not-a-real-user-password")
                        .expect("valid dummy password")
                })
                .clone()
        });
        security::verify_password(&input.password, &hash)
    })
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "password processing failed",
        )
    })?;
    if !valid || user.is_none() {
        return Err((StatusCode::UNAUTHORIZED, "invalid credentials"));
    }
    let (token, digest) = security::token();
    pool.database.collection::<Document>("sessions").insert_one(doc! {"token_hash": digest, "user_id": user.ok_or((StatusCode::UNAUTHORIZED, "invalid credentials"))?, "expires_at": DateTime::from_millis(DateTime::now().timestamp_millis() + 86_400_000)}).await.map_err(|_| DB_ERROR)?;
    Ok(Json(Session {
        token,
        expires_in_seconds: 86400,
    }))
}
pub async fn logout(
    State(pool): State<MongoStore>,
    headers: HeaderMap,
) -> ApiResult<serde_json::Value> {
    security::authenticate(&pool, &headers).await?;
    let token = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or((StatusCode::UNAUTHORIZED, "authentication required"))?;
    pool.database
        .collection::<Document>("sessions")
        .delete_one(doc! {"token_hash": security::digest(token)})
        .await
        .map_err(|_| DB_ERROR)?;
    Ok(Json(serde_json::json!({"logged_out":true})))
}
pub async fn publish(
    State(pool): State<MongoStore>,
    headers: HeaderMap,
    Json(input): Json<Publication>,
) -> ApiResult<serde_json::Value> {
    let user = security::authenticate(&pool, &headers).await?;
    if ruvex_core::paths::slug(&input.slug).is_err()
        || input.name.trim().is_empty()
        || input.name.len() > 200
        || input.description.trim().is_empty()
        || input.description.len() > 4000
        || input.language.trim().is_empty()
        || input.language.len() > 100
        || !valid_version(&input.version, &input.source_url, &input.checksum)
    {
        return Err((StatusCode::BAD_REQUEST, "invalid template metadata"));
    }
    let owner = pool
        .database
        .collection::<Document>("users")
        .find_one(doc! {"_id": &user})
        .await
        .map_err(|_| DB_ERROR)?
        .ok_or((StatusCode::UNAUTHORIZED, "user missing"))?;
    let maintainer = owner.get_str("username").map_err(|_| DB_ERROR)?;
    crate::artifact::verify(&input.source_url, &input.checksum).await?;
    let release = doc! {"version": &input.version, "source_url": &input.source_url, "checksum": &input.checksum, "created_at": DateTime::now()};
    let result = pool.database.collection::<Document>("templates").insert_one(doc! {
        "slug": &input.slug, "name": &input.name, "description": &input.description, "language": &input.language,
        "owner_id": user, "maintainer": maintainer, "version": &input.version, "source_url": &input.source_url,
        "versions": [release], "visibility": "visible", "category": "other", "tags": Vec::<String>::new(),
        "created_at": DateTime::now(), "updated_at": DateTime::now()
    }).await;
    match result {
        Ok(_) => {}
        Err(error) if duplicate_key(&error) => {
            return Err((StatusCode::CONFLICT, "template already exists"))
        }
        Err(_) => return Err(DB_ERROR),
    }
    Ok(Json(
        serde_json::json!({"published":input.slug, "version":input.version}),
    ))
}
pub async fn publish_version(
    State(pool): State<MongoStore>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Json(input): Json<Version>,
) -> ApiResult<serde_json::Value> {
    let user = security::authenticate(&pool, &headers).await?;
    if ruvex_core::paths::slug(&slug).is_err()
        || !valid_version(&input.version, &input.source_url, &input.checksum)
    {
        return Err((StatusCode::BAD_REQUEST, "invalid version metadata"));
    }
    let stored = pool
        .database
        .collection::<Document>("templates")
        .find_one(doc! {"slug": &slug})
        .projection(doc! {"owner_id": 1})
        .await
        .map_err(|_| DB_ERROR)?
        .ok_or((StatusCode::NOT_FOUND, "template not found"))?;
    if stored.get_str("owner_id").ok() != Some(user.as_str()) {
        return Err((StatusCode::FORBIDDEN, "not the template owner"));
    }
    crate::artifact::verify(&input.source_url, &input.checksum).await?;
    if !pool
        .add_version(
            &slug,
            &user,
            &input.version,
            &input.source_url,
            &input.checksum,
        )
        .await
        .map_err(|_| DB_ERROR)?
    {
        return Err((
            StatusCode::CONFLICT,
            "version already exists or history limit reached",
        ));
    }
    Ok(Json(
        serde_json::json!({"published":slug,"version":input.version}),
    ))
}
#[derive(Deserialize)]
pub struct VersionQuery {
    limit: Option<u32>,
    offset: Option<u32>,
    version: Option<String>,
}

pub async fn versions(
    State(pool): State<MongoStore>,
    Path(slug): Path<String>,
    Query(query): Query<VersionQuery>,
) -> ApiResult<Vec<PublishedVersion>> {
    if ruvex_core::paths::slug(&slug).is_err() {
        return Err((StatusCode::BAD_REQUEST, "invalid slug"));
    }
    let limit = query.limit.unwrap_or(100);
    let offset = query.offset.unwrap_or(0);
    if !(1..=100).contains(&limit) || offset > 100_000 {
        return Err((StatusCode::BAD_REQUEST, "invalid version page"));
    }
    let projection = if let Some(version) = query.version {
        if version.len() > 100 || semver::Version::parse(&version).is_err() {
            return Err((StatusCode::BAD_REQUEST, "invalid version"));
        }
        doc! { "$filter": { "input": "$versions", "as": "v", "cond": { "$eq": ["$$v.version", version] }, "limit": 1 } }
    } else {
        doc! { "$slice": [{ "$reverseArray": "$versions" }, i64::from(offset), i64::from(limit)] }
    };
    let mut cursor = pool
        .database
        .collection::<Document>("templates")
        .aggregate([
            doc! { "$match": { "slug": slug, "visibility": "visible" } },
            doc! { "$limit": 1 },
            doc! { "$project": { "_id": 0, "versions": projection } },
        ])
        .await
        .map_err(|_| DB_ERROR)?;
    if !cursor.advance().await.map_err(|_| DB_ERROR)? {
        return Ok(Json(Vec::new()));
    }
    let row: Document = cursor.deserialize_current().map_err(|_| DB_ERROR)?;
    let releases = row.get_array("versions").map_err(|_| DB_ERROR)?;
    let rows = releases
        .iter()
        .map(|release| mongodb::bson::from_bson(release.clone()).map_err(|_| DB_ERROR))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(rows))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_rejects_bad_versions() {
        assert!(valid_version(
            "1.0.0",
            "https://example.com/a",
            &"a".repeat(64)
        ));
        assert!(!valid_version(
            "1.0.0",
            "http://example.com/a",
            &"a".repeat(64)
        ));
        assert!(!valid_version(
            "not-a-version",
            "https://example.com/a",
            &"a".repeat(64)
        ));
        assert!(!valid_version("1.0.0", "https://example.com/a", "abc"));
    }

    #[tokio::test]
    #[ignore = "requires RUVEX_TEST_MONGODB_URI"]
    async fn mongo_enforces_ownership_and_duplicate_version_rejection() {
        let uri = std::env::var("RUVEX_TEST_MONGODB_URI").unwrap();
        let name = format!("ruvex_test_{}", Uuid::new_v4().simple());
        let store = MongoStore::connect(&uri, &name).await.unwrap();
        store.ensure_indexes().await.unwrap();
        let templates = store.database.collection::<Document>("templates");
        templates
            .insert_one(
                doc! {"slug": "sample", "owner_id": "owner", "versions": Vec::<Document>::new()},
            )
            .await
            .unwrap();
        assert!(!store
            .add_version("sample", "other", "1.0.0", "https://example.com/a", "test")
            .await
            .unwrap());
        assert!(store
            .add_version("sample", "owner", "1.0.0", "https://example.com/a", "test")
            .await
            .unwrap());
        assert!(!store
            .add_version("sample", "owner", "1.0.0", "https://example.com/a", "test")
            .await
            .unwrap());
        let bucket = format!("fixture:{}", Uuid::new_v4());
        let (first, second) =
            tokio::join!(store.increment_rate(&bucket), store.increment_rate(&bucket));
        let mut counts = [first.unwrap(), second.unwrap()];
        counts.sort();
        assert_eq!(counts, [1, 2]);

        let credentials = || Credentials {
            username: "moderator".into(),
            password: "test-passphrase-123".into(),
        };
        let _ = register(State(store.clone()), Json(credentials()))
            .await
            .unwrap();
        assert_eq!(
            register(State(store.clone()), Json(credentials()))
                .await
                .unwrap_err()
                .0,
            StatusCode::CONFLICT
        );
        let Json(session) = login(State(store.clone()), Json(credentials()))
            .await
            .unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::AUTHORIZATION,
            format!("Bearer {}", session.token).parse().unwrap(),
        );
        assert!(security::authenticate(&store, &headers).await.is_ok());
        let _ = logout(State(store.clone()), headers.clone()).await.unwrap();
        assert_eq!(
            security::authenticate(&store, &headers)
                .await
                .unwrap_err()
                .0,
            StatusCode::UNAUTHORIZED
        );

        store
            .database
            .collection::<Document>("sessions")
            .insert_one(doc! {
                "token_hash": "expired", "user_id": "owner", "expires_at": DateTime::from_millis(0)
            })
            .await
            .unwrap();
        assert_eq!(store.session_user("expired").await.unwrap(), None);
        store.database.drop().await.unwrap();
    }
}
