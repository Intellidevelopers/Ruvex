use crate::DB_ERROR;
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{ConnectInfo, Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use rand::{rngs::OsRng, RngCore};
use ruvex_registry_server::mongo::MongoStore;
use sha2::{Digest, Sha256};
use std::{
    net::{IpAddr, SocketAddr},
    sync::Arc,
};

pub fn hash_password(password: &str) -> Result<String, ()> {
    if !(12..=128).contains(&password.len()) {
        return Err(());
    }
    Argon2::default()
        .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|s| s.to_string())
        .map_err(|_| ())
}
pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}
pub fn token() -> (String, String) {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let token = hex::encode(bytes);
    let digest = digest(&token);
    (token, digest)
}
pub fn digest(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
pub async fn authenticate(
    pool: &MongoStore,
    headers: &axum::http::HeaderMap,
) -> Result<String, (StatusCode, &'static str)> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or((StatusCode::UNAUTHORIZED, "authentication required"))?;
    pool.session_user(&digest(token))
        .await
        .map_err(|_| DB_ERROR)?
        .ok_or((StatusCode::UNAUTHORIZED, "invalid or expired session"))
}

#[derive(Clone)]
pub struct RateState {
    pub pool: MongoStore,
    pub trusted_proxies: Arc<Vec<IpAddr>>,
}

/// Walk from the actual peer toward the origin; only trusted hops may assert another hop.
fn client_ip(peer: IpAddr, forwarded: Option<&str>, trusted: &[IpAddr]) -> Result<IpAddr, ()> {
    if !trusted.contains(&peer) {
        return Ok(peer);
    }
    let Some(forwarded) = forwarded else {
        return Ok(peer);
    };
    if forwarded.len() > 1024 {
        return Err(());
    }
    let chain: Vec<IpAddr> = forwarded
        .split(',')
        .map(|part| part.trim().parse::<IpAddr>().map_err(|_| ()))
        .collect::<Result<_, _>>()?;
    if chain.is_empty() || chain.len() > 16 {
        return Err(());
    }
    let mut current = peer;
    for hop in chain.into_iter().rev() {
        if !trusted.contains(&current) {
            break;
        }
        current = hop;
    }
    Ok(current)
}

/// MongoDB-backed per-client fixed window, shared by all server instances.
pub async fn rate_limit(
    State(state): State<RateState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let forwarded = if state.trusted_proxies.contains(&peer.ip()) {
        let mut headers = request.headers().get_all("x-forwarded-for").iter();
        let first = headers.next();
        if headers.next().is_some() {
            return (StatusCode::BAD_REQUEST, "ambiguous forwarded address").into_response();
        }
        match first {
            Some(v) => match v.to_str() {
                Ok(s) => Some(s),
                Err(_) => {
                    return (StatusCode::BAD_REQUEST, "invalid forwarded address").into_response()
                }
            },
            None => None,
        }
    } else {
        None
    };
    let ip = match client_ip(peer.ip(), forwarded, &state.trusted_proxies) {
        Ok(ip) => ip,
        Err(_) => return (StatusCode::BAD_REQUEST, "invalid forwarded address").into_response(),
    };
    let sensitive = request.uri().path().starts_with("/api/v1/auth/");
    let bucket = format!("{}:{}", ip, if sensitive { "auth" } else { "api" });
    let threshold = if sensitive { 10 } else { 120 };
    let count = state.pool.increment_rate(&bucket).await;
    match count {
        Ok(count) if count <= threshold => next.run(request).await,
        Ok(_) => (
            StatusCode::TOO_MANY_REQUESTS,
            "rate limit exceeded; retry later",
        )
            .into_response(),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "rate limiter unavailable").into_response(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn password_and_token_security() {
        assert!(hash_password("short").is_err());
        let hash = hash_password("a longer passphrase").unwrap();
        assert!(!hash.contains("a longer passphrase"));
        assert!(verify_password("a longer passphrase", &hash));
        assert!(!verify_password("wrong password", &hash));
        let (token, stored) = token();
        assert_ne!(token, stored);
        assert_eq!(digest(&token), stored);
    }
    #[test]
    fn forwarded_addresses_require_trusted_peer_and_chain() {
        let proxy: IpAddr = "127.0.0.1".parse().unwrap();
        let client: IpAddr = "203.0.113.8".parse().unwrap();
        let attacker: IpAddr = "198.51.100.9".parse().unwrap();
        assert_eq!(
            client_ip(attacker, Some("203.0.113.8"), &[proxy]).unwrap(),
            attacker
        );
        assert_eq!(
            client_ip(proxy, Some("198.51.100.9, 203.0.113.8"), &[proxy]).unwrap(),
            client
        );
        assert!(client_ip(proxy, Some("invalid"), &[proxy]).is_err());
    }
}
