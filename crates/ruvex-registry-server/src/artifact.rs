use axum::http::StatusCode;
use reqwest::{redirect::Policy, Certificate, Client, Url};
use sha2::{Digest, Sha256};
use std::{sync::OnceLock, time::Duration};
use tokio::sync::Semaphore;

type Failure = (StatusCode, &'static str);
const UNAVAILABLE: Failure = (StatusCode::BAD_GATEWAY, "artifact download failed");
const LIMIT: usize = 64 * 1024 * 1024;
static SLOTS: Semaphore = Semaphore::const_new(4);
static CLIENT: OnceLock<Client> = OnceLock::new();

fn client() -> Result<Client, Failure> {
    if let Some(client) = CLIENT.get() {
        return Ok(client.clone());
    }
    let mut builder = Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(5));
    if let Some(path) = std::env::var_os("RUVEX_EXTRA_CA_CERT") {
        let pem = std::fs::read(path).map_err(|_| UNAVAILABLE)?;
        builder =
            builder.add_root_certificate(Certificate::from_pem(&pem).map_err(|_| UNAVAILABLE)?);
    }
    let client = builder.build().map_err(|_| UNAVAILABLE)?;
    Ok(CLIENT.get_or_init(|| client).clone())
}

pub async fn verify(source: &str, expected: &str) -> Result<(), Failure> {
    let url = Url::parse(source).map_err(|_| UNAVAILABLE)?;
    let origins = std::env::var("RUVEX_ARTIFACT_ORIGINS")
        .unwrap_or_else(|_| "https://codeload.github.com".to_owned());
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || !origins
            .split(',')
            .any(|origin| origin.trim() == url.origin().ascii_serialization())
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "artifact origin is not allowed",
        ));
    }
    let _permit = SLOTS
        .try_acquire()
        .map_err(|_| (StatusCode::TOO_MANY_REQUESTS, "artifact verifier busy"))?;
    let mut response = client()?.get(url).send().await.map_err(|_| UNAVAILABLE)?;
    if response.status() != StatusCode::OK {
        return Err(UNAVAILABLE);
    }
    let oversized = (StatusCode::PAYLOAD_TOO_LARGE, "artifact exceeds limit");
    if response.content_length().is_some_and(|n| n > LIMIT as u64) {
        return Err(oversized);
    }
    let mut digest = Sha256::new();
    let mut size = 0;
    while let Some(chunk) = response.chunk().await.map_err(|_| UNAVAILABLE)? {
        size += chunk.len();
        if size > LIMIT {
            return Err(oversized);
        }
        digest.update(chunk);
    }
    if size == 0 || hex::encode(digest.finalize()) != expected {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "artifact checksum mismatch",
        ));
    }
    Ok(())
}
