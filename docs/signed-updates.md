# Signed release installation

Configure an HTTPS `update_url` and pin the maintainer's 32-byte Ed25519 public key as 64 hex characters in `RUVEX_RELEASE_PUBLIC_KEY`. Obtain the key through a trusted channel independent of the update feed. Run `ruvex update --install` on a standalone installation with a writable executable directory.

The feed serves `latest.signed.json` with `payload_hex` and `signature_hex`. The payload is the exact UTF-8 JSON document signed by the maintainer. It contains `purpose` set to `ruvex-release-v1`, `identity` set to `ruvex`, a semantic `version`, `target`, a direct HTTPS executable `url`, and the lowercase `sha256` of the executable. Targets use OS, architecture, and ABI, for example `windows-x86_64-msvc` or `linux-x86_64-gnu`. macOS uses `native` for the ABI.

Sign the exact payload bytes with a maintained Ed25519 tool. With OpenSSL use `openssl pkeyutl -sign -rawin -inkey release-key.pem -in payload.json -out signature.bin`. Hex-encode both files without whitespace for the envelope. Keep the private key out of the registry and source repository.

The CLI verifies the manifest before trusting its fields, rejects downgrades and mismatched targets, and verifies the executable before installation. It retains the old binary in a sibling `.ruvex-previous` directory. Move that directory to a safe location before another update. On Windows the updater moves the running image to this backup before installing the new file and attempts to restore it if placement fails. A local signed-feed test can use a loopback HTTP server. Remote release feeds and downloads require HTTPS.

For registry templates, use `ruvex create TEMPLATE PROJECT --registry NAME --version VERSION --provenance signature.json` with the publisher's independently obtained key in `RUVEX_TEMPLATE_PUBLIC_KEY`. Use the same envelope format with purpose `ruvex-template-v1`, identity set to the template slug, and target `template-zip`. The signed version, URL, and digest must all match the registry entry. Ruvex checks the downloaded bytes before extraction.
