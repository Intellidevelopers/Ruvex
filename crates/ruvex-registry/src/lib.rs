//! Unauthenticated public registry requests and verified artifact downloads.
use anyhow::{bail, Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    path::Path,
    time::Duration,
};

pub mod provenance;

const MAX_RESPONSE: usize = 2 * 1024 * 1024;
const MAX_ARTIFACT: usize = 64 * 1024 * 1024;

fn client_builder() -> Result<reqwest::ClientBuilder> {
    let builder = reqwest::Client::builder();
    let Some(path) = std::env::var_os("RUVEX_EXTRA_CA_CERT") else {
        return Ok(builder);
    };
    let file = std::fs::File::open(path).context("cannot open RUVEX_EXTRA_CA_CERT")?;
    if !file.metadata()?.is_file() {
        bail!("extra CA must be a regular PEM file");
    }
    let mut pem = Vec::new();
    file.take(65537).read_to_end(&mut pem)?;
    if pem.len() > 65536 {
        bail!("extra CA certificate exceeds 64 KiB");
    }
    let certificate =
        reqwest::Certificate::from_pem(&pem).context("invalid extra CA certificate")?;
    Ok(builder.add_root_certificate(certificate))
}

/// Account credentials are sent only to the selected registry and are never persisted.
pub async fn account(base: &str, action: &str, username: &str, password: &str) -> Result<Value> {
    if !matches!(action, "login" | "register") {
        bail!("invalid account action");
    }
    if username.len() > 32 || password.len() > 128 || username.is_empty() || password.is_empty() {
        bail!("invalid credential length");
    }
    let mut url = ruvex_core::paths::registry_url(base)?;
    url.set_path(&format!(
        "{}/api/v1/auth/{action}",
        url.path().trim_end_matches('/')
    ));
    let client = client_builder()?
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let mut response = client
        .post(url)
        .json(&serde_json::json!({"username": username, "password": password}))
        .send()
        .await
        .context("registry authentication request failed")?
        .error_for_status()?;
    if response
        .content_length()
        .is_some_and(|size| size > MAX_RESPONSE as u64)
    {
        bail!("registry response is too large");
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE {
            bail!("registry response is too large");
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(serde_json::from_slice(&bytes)?)
}

/// Submit JSON with a bearer token supplied by the caller; never log the token.
pub async fn authenticated_post(
    base: &str,
    path: &str,
    token: &str,
    payload: &Value,
) -> Result<Value> {
    let mut url = ruvex_core::paths::registry_url(base)?;
    if path.split('/').any(|part| part == ".." || part == ".") || path.contains(['?', '#', '\\']) {
        bail!("invalid registry endpoint");
    }
    if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("RUVEX_REGISTRY_TOKEN must be a 64-character bearer token");
    }
    url.set_path(&format!(
        "{}/{}",
        url.path().trim_end_matches('/'),
        path.trim_start_matches('/')
    ));
    let client = client_builder()?
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let mut response = client
        .post(url)
        .bearer_auth(token)
        .json(payload)
        .send()
        .await
        .context("registry request failed")?
        .error_for_status()?;
    if response
        .content_length()
        .is_some_and(|size| size > MAX_RESPONSE as u64)
    {
        bail!("registry response is too large");
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE {
            bail!("registry response is too large");
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(serde_json::from_slice(&bytes)?)
}

pub async fn public_get(base: &str, path: &str, query: Option<&str>) -> Result<Value> {
    let params: Vec<_> = query.into_iter().map(|value| ("q", value)).collect();
    public_get_with_params(base, path, &params).await
}

pub async fn public_get_with_params(
    base: &str,
    path: &str,
    params: &[(&str, &str)],
) -> Result<Value> {
    let mut url = ruvex_core::paths::registry_url(base)?;
    if path.split('/').any(|part| part == ".." || part == ".") || path.contains(['?', '#', '\\']) {
        bail!("invalid registry endpoint");
    }
    url.set_path(&format!(
        "{}/{}",
        url.path().trim_end_matches('/'),
        path.trim_start_matches('/')
    ));
    if !params.is_empty() {
        url.query_pairs_mut().extend_pairs(params.iter().copied());
    }
    let client = client_builder()?
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let mut response = client
        .get(url)
        .send()
        .await
        .context("registry unavailable; local templates still work offline")?
        .error_for_status()?;
    if response
        .content_length()
        .is_some_and(|size| size > MAX_RESPONSE as u64)
    {
        bail!("registry response is too large");
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE {
            bail!("registry response is too large");
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(serde_json::from_slice(&bytes)?)
}
fn check_digest(expected: &str, actual: &[u8]) -> Result<()> {
    if expected.len() != 64
        || !expected
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        bail!("invalid registry SHA-256 checksum");
    }
    if hex::encode(actual) != expected {
        bail!("checksum mismatch; download discarded");
    }
    Ok(())
}
pub async fn download(url: &str, expected: &str, destination: &Path) -> Result<usize> {
    download_artifact(url, expected, destination, false).await
}

/// Downloads bytes pinned by verified release metadata. HTTP is restricted to loopback.
pub async fn download_signed_release(
    url: &str,
    expected: &str,
    destination: &Path,
) -> Result<usize> {
    download_artifact(url, expected, destination, true).await
}

async fn download_artifact(
    url: &str,
    expected: &str,
    destination: &Path,
    allow_loopback: bool,
) -> Result<usize> {
    let parsed = ruvex_core::paths::registry_url(url)?;
    if parsed.scheme() != "https" && !allow_loopback {
        bail!("template downloads require HTTPS");
    }
    ruvex_core::paths::reject_symlink(destination)?;
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !parent.is_dir() {
        bail!("download destination parent does not exist");
    }
    let client = client_builder()?
        .timeout(Duration::from_secs(60))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let mut response = client
        .get(parsed)
        .send()
        .await
        .context("template download failed")?
        .error_for_status()?;
    if response
        .content_length()
        .is_some_and(|size| size > MAX_ARTIFACT as u64)
    {
        bail!("template download exceeds 64 MiB");
    }
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    let mut hash = Sha256::new();
    let mut total = 0usize;
    while let Some(chunk) = response.chunk().await? {
        total = total
            .checked_add(chunk.len())
            .context("download too large")?;
        if total > MAX_ARTIFACT {
            bail!("template download exceeds 64 MiB");
        }
        hash.update(&chunk);
        staged.write_all(&chunk)?;
    }
    check_digest(expected, &hash.finalize())?;
    staged.as_file().sync_all()?;
    staged
        .persist_noclobber(destination)
        .map_err(|e| e.error)
        .context("cannot save verified download; destination may already exist")?;
    Ok(total)
}

/// Extract a verified ZIP into a fresh private directory. Never follows archive links.
pub fn extract_zip(archive: &Path, destination: &Path) -> Result<()> {
    const MAX_FILES: usize = 10_000;
    const MAX_EXPANDED: u64 = 128 * 1024 * 1024;
    const MAX_ENTRY: u64 = 16 * 1024 * 1024;
    ruvex_core::paths::reject_symlink(destination)?;
    if !destination.is_dir() || std::fs::read_dir(destination)?.next().is_some() {
        bail!("extraction directory must be empty");
    }
    let file = std::fs::File::open(archive)?;
    let mut zip =
        zip::ZipArchive::new(file).context("registry artifact is not a supported ZIP archive")?;
    if zip.len() > MAX_FILES {
        bail!("archive contains too many entries");
    }
    let mut total = 0u64;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).context("invalid ZIP entry")?;
        let raw_name = entry.name().context("invalid ZIP entry name")?.into_owned();
        let name = if entry.is_dir() {
            raw_name.strip_suffix('/').unwrap_or(&raw_name)
        } else {
            &raw_name
        };
        ruvex_core::paths::safe_relative(name).context("unsafe archive path")?;
        if entry.unix_mode().is_some_and(|m| {
            let kind = m & 0o170000;
            kind != 0 && kind != 0o100000 && kind != 0o040000
        }) {
            bail!("archive contains a symbolic link or special file");
        }
        if entry.size() > MAX_ENTRY {
            bail!("archive entry exceeds size limit");
        }
        total = total
            .checked_add(entry.size())
            .context("archive size overflow")?;
        if total > MAX_EXPANDED {
            bail!("archive exceeds expanded size limit");
        }
        let target = destination.join(name);
        if entry.is_dir() {
            std::fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .context("duplicate or conflicting ZIP entry")?;
        let mut limited = (&mut entry).take(MAX_ENTRY + 1);
        let written = std::io::copy(&mut limited, &mut output)?;
        if written > MAX_ENTRY || written != entry.size() {
            bail!("archive entry size mismatch or limit exceeded");
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_checksum() {
        let digest = Sha256::digest(b"abc");
        assert!(check_digest(
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            &digest
        )
        .is_ok());
        assert!(check_digest(&"0".repeat(64), &digest).is_err());
        assert!(check_digest("invalid", &digest).is_err());
    }
    #[tokio::test]
    async fn authenticated_requests_reject_bad_token_before_network() {
        let result = authenticated_post(
            "https://example.com",
            "api/v1/templates",
            "short",
            &serde_json::json!({}),
        )
        .await;
        assert!(result.unwrap_err().to_string().contains("TOKEN"));
    }
    #[test]
    fn zip_extraction_rejects_traversal_and_preserves_outside_files() {
        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("bad.zip");
        let file = std::fs::File::create(&archive).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        writer
            .start_file("../escape.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"bad").unwrap();
        writer.finish().unwrap();
        let dest = root.path().join("out");
        std::fs::create_dir(&dest).unwrap();
        assert!(extract_zip(&archive, &dest).is_err());
        assert!(!root.path().join("escape.txt").exists());
    }
    #[test]
    fn zip_extraction_accepts_nested_files() {
        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("good.zip");
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
        writer
            .start_file("src/main.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"content").unwrap();
        writer.finish().unwrap();
        let dest = root.path().join("out");
        std::fs::create_dir(&dest).unwrap();
        extract_zip(&archive, &dest).unwrap();
        assert_eq!(
            std::fs::read(dest.join("src/main.txt")).unwrap(),
            b"content"
        );
    }
}
