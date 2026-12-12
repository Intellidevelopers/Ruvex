//! MongoDB connection and index provisioning for the registry migration.
//!
//! Version history is embedded in each template document so publishing a version
//! and updating the current release can be performed as one atomic document update.
use anyhow::{bail, Context, Result};
use mongodb::{
    bson::{doc, Document},
    options::{ClientOptions, IndexOptions},
    Client, Database, IndexModel,
};
use std::time::Duration;

#[derive(Clone)]
pub struct MongoStore {
    pub database: Database,
}

impl MongoStore {
    pub async fn from_env() -> Result<Self> {
        let uri = std::env::var("MONGODB_URI").context("MONGODB_URI must be set")?;
        let database = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "ruvex".into());
        Self::connect(&uri, &database).await
    }
    pub async fn connect(uri: &str, database_name: &str) -> Result<Self> {
        if database_name.is_empty()
            || database_name.len() > 63
            || database_name
                .chars()
                .any(|c| c.is_control() || "/\\. \"$".contains(c))
        {
            bail!("invalid MongoDB database name");
        }
        let mut options = ClientOptions::parse(uri)
            .await
            .map_err(|_| anyhow::anyhow!("invalid MongoDB connection configuration"))?;
        options.app_name = Some("ruvex-registry".into());
        options.server_selection_timeout = Some(Duration::from_secs(10));
        let client =
            Client::with_options(options).context("could not initialize MongoDB client")?;
        let database = client.database(database_name);
        database
            .run_command(doc! {"ping": 1})
            .await
            .map_err(|_| anyhow::anyhow!("MongoDB connection failed"))?;
        Ok(Self { database })
    }

    pub async fn ensure_indexes(&self) -> Result<()> {
        for (collection, keys, unique, ttl) in [
            ("users", doc! {"username": 1}, true, false),
            ("sessions", doc! {"token_hash": 1}, true, false),
            ("sessions", doc! {"expires_at": 1}, false, true),
            ("templates", doc! {"slug": 1}, true, false),
            (
                "templates",
                doc! {"visibility": 1, "category": 1, "slug": 1},
                false,
                false,
            ),
            ("templates", doc! {"visibility": 1, "tags": 1}, false, false),
            ("reports", doc! {"status": 1, "created_at": 1}, false, false),
            ("rate_limits", doc! {"expires_at": 1}, false, true),
        ] {
            let mut options = IndexOptions::default();
            options.unique = Some(unique);
            if ttl {
                options.expire_after = Some(Duration::ZERO);
            }
            let index = IndexModel::builder().keys(keys).options(options).build();
            self.database
                .collection::<Document>(collection)
                .create_index(index)
                .await
                .with_context(|| format!("could not create {collection} index"))?;
        }
        Ok(())
    }

    /// The owner predicate and duplicate-version predicate are evaluated atomically.
    pub async fn add_version(
        &self,
        slug: &str,
        owner: &str,
        version: &str,
        source_url: &str,
        checksum: &str,
    ) -> Result<bool> {
        let release = doc! {"version": version, "source_url": source_url, "checksum": checksum, "created_at": mongodb::bson::DateTime::now()};
        let result = self.database.collection::<Document>("templates").update_one(
            doc! {"slug": slug, "owner_id": owner, "versions.version": {"$ne": version}, "versions.999": {"$exists": false}},
            doc! {"$push": {"versions": release}, "$set": {"version": version, "source_url": source_url, "updated_at": mongodb::bson::DateTime::now()}},
        ).await.context("cannot publish version")?;
        Ok(result.modified_count == 1)
    }

    /// Enforce expiry in queries; TTL cleanup is asynchronous and is not an auth check.
    pub async fn session_user(&self, token_hash: &str) -> Result<Option<String>> {
        let session = self
            .database
            .collection::<Document>("sessions")
            .find_one(doc! {
                "token_hash": token_hash,
                "expires_at": {"$gt": mongodb::bson::DateTime::now()}
            })
            .await
            .context("cannot read session")?;
        session
            .map(|value| {
                value
                    .get_str("user_id")
                    .map(str::to_owned)
                    .context("invalid stored session")
            })
            .transpose()
    }

    /// A unique _id makes concurrent increments a shared atomic rate bucket.
    pub async fn increment_rate(&self, bucket: &str) -> Result<i64> {
        use mongodb::{bson::DateTime, options::ReturnDocument};
        let now = DateTime::now().timestamp_millis();
        let minute = now / 60_000;
        let key = format!("{bucket}:{minute}");
        let update = doc! {
            "$inc": {"requests": 1i64},
            "$setOnInsert": {"expires_at": DateTime::from_millis((minute + 2) * 60_000)}
        };
        let collection = self.database.collection::<Document>("rate_limits");
        // A first-insert collision can occur when separate callers upsert together.
        let result = collection
            .find_one_and_update(doc! {"_id": &key}, update.clone())
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await;
        let value = match result {
            Ok(value) => value,
            Err(error) if duplicate_key(&error) => collection
                .find_one_and_update(doc! {"_id": key}, update)
                .return_document(ReturnDocument::After)
                .await
                .context("cannot increment rate limit")?,
            Err(_) => anyhow::bail!("cannot increment rate limit"),
        }
        .context("rate bucket disappeared")?;
        value.get_i64("requests").context("invalid rate counter")
    }
}

pub fn duplicate_key(error: &mongodb::error::Error) -> bool {
    use mongodb::error::{ErrorKind, WriteFailure};
    match error.kind.as_ref() {
        ErrorKind::Write(WriteFailure::WriteError(error)) => error.code == 11000,
        ErrorKind::Command(error) => error.code == 11000,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejects_invalid_database_name_before_network_access() {
        for name in ["", "bad/name", "bad.name", "bad name", "$bad"] {
            let result = MongoStore::connect("mongodb://127.0.0.1:1", name).await;
            assert!(result.is_err(), "unexpectedly accepted {name:?}");
        }
    }
}
