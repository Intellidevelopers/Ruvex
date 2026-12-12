use anyhow::{bail, Context, Result};
use ring::signature::{UnparsedPublicKey, ED25519};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub purpose: String,
    pub identity: String,
    pub version: String,
    pub target: String,
    pub url: String,
    pub sha256: String,
}

/// Verify the exact signed JSON bytes before decoding any artifact metadata.
pub fn verify(envelope: Value, public_key: &str) -> Result<Artifact> {
    let key = hex::decode(public_key).context("invalid trusted public key")?;
    let payload = envelope["payload_hex"]
        .as_str()
        .context("signed metadata lacks payload")?;
    let signature = envelope["signature_hex"]
        .as_str()
        .context("signed metadata lacks signature")?;
    if key.len() != 32 || signature.len() != 128 || payload.len() > 16_384 {
        bail!("invalid signed artifact metadata size");
    }
    let payload = hex::decode(payload).context("invalid signed payload encoding")?;
    let signature = hex::decode(signature).context("invalid artifact signature encoding")?;
    UnparsedPublicKey::new(&ED25519, key)
        .verify(&payload, &signature)
        .map_err(|_| anyhow::anyhow!("artifact metadata signature verification failed"))?;
    let artifact: Artifact = serde_json::from_slice(&payload).context("invalid signed metadata")?;
    if artifact.sha256.len() != 64
        || !artifact
            .sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        bail!("signed metadata has an invalid SHA-256 digest");
    }
    Ok(artifact)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    #[test]
    fn accepts_signed_metadata_and_rejects_tampering() {
        let key = Ed25519KeyPair::from_seed_unchecked(&[42; 32]).unwrap();
        let payload = serde_json::json!({
            "purpose": "ruvex-release-v1", "identity": "ruvex", "version": "2.0.0",
            "target": "test", "url": "https://example.com/ruvex", "sha256": "a".repeat(64)
        })
        .to_string();
        let signature = hex::encode(key.sign(payload.as_bytes()).as_ref());
        let public = hex::encode(key.public_key().as_ref());
        let envelope = |body: &str| serde_json::json!({"payload_hex":hex::encode(body), "signature_hex":signature});
        assert_eq!(
            verify(envelope(&payload), &public).unwrap().version,
            "2.0.0"
        );
        assert!(verify(envelope(&payload.replace("2.0.0", "3.0.0")), &public).is_err());
    }
}
