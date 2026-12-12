# Getting started

Install stable Rust and the platform build prerequisites, then run `cargo run -p ruvex-cli -- --help` from this checkout. Run `cargo run -p ruvex-cli --` in an interactive terminal for the welcome menu. For an offline, non-interactive example:

```sh
cargo run -p ruvex-cli -- list --offline
cargo run -p ruvex-cli -- create rust-cli my-project --offline --no-interactive
```

Use `--output PATH` to choose a destination and `--var KEY=VALUE` (or `--variable KEY=VALUE`) for defined variables. Variables can also be set through `RUVEX_VAR_<UPPERCASE_NAME>`; CLI values take precedence over environment variables, which take precedence over template defaults. Boolean, number and multiselect values use JSON syntax. Avoid passing secrets in command-line arguments, which may be visible to other processes. Existing destinations are refused. Local templates can be validated and registered with `ruvex template validate PATH` and `ruvex template add PATH`. Run `ruvex registry add NAME URL` to configure public discovery. Local generation does not contact the registry.

`--force` explicitly replaces an existing directory only after rendering succeeds. Ruvex moves the previous directory into a uniquely named sibling `.ruvex-backup-*/original` and prints the path; backups are retained for manual review or restoration. If committing the replacement fails, Ruvex attempts to restore the original and reports the backup path if restoration fails. Do not use it in directories controlled by an untrusted concurrent process; abrupt termination between renames may require manual restoration. This flow has not yet been compiled or cross-platform tested.

Registry project creation uses `ruvex create TEMPLATE PROJECT --registry NAME --version VERSION`. Registry `source_url` must point directly to a ZIP with `ruvex.toml` at the archive root and whose exact bytes match the published SHA-256 digest. Extraction rejects traversal paths, links, special files, duplicates, and oversized content. This verifies content against registry metadata, not publisher trust. Hooks still require individual interactive approval.

`ruvex update` checks `<update_url>/latest.json` when an HTTPS `update_url` is configured in `config.toml`. The JSON must contain a semantic-version `version` string. This command reports availability and does not install updates; no default feed is configured.

To stage a release without changing the running binary, a feed can also supply an HTTPS `artifact_url`. Run `ruvex update --download PATH --sha256 DIGEST`, using a SHA-256 obtained independently from a trusted release channel. The download refuses an existing destination and verifies bytes before saving. Install the verified artifact using your platform's normal process after exiting Ruvex. For signed executable installation, see [signed updates](signed-updates.md). A default update feed is not configured.

This workspace and its templates are still under development and have not been verified with a complete build. See [security](security.md) and [registry](registry.md).
