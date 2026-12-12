# Architecture

The Cargo workspace separates terminal presentation (`ruvex-cli`), shared paths and configuration (`ruvex-core`), manifest parsing and MiniJinja rendering (`ruvex-template`), staging and filesystem generation (`ruvex-generator`), Git snapshots (`ruvex-git`), opt-in process execution (`ruvex-hooks`), public registry access and artifact integrity (`ruvex-registry`), and the independent MongoDB service (`ruvex-registry-server`). The registry operator binary is part of the server package.

Templates are embedded at compile time. Generation validates the manifest and input, renders into a sibling temporary directory, and commits using platform-specific no-replace operations. Unsupported platforms fail closed. A registry is optional and is not consulted for built-in generation. Downloaded registry artifacts are verified and saved but cannot yet be extracted or installed by the CLI.

Configuration uses platform directories and a TOML file with a lock for updates. `RUVEX_HOME` overrides the locations for isolated use. This code has not yet been compiled or reviewed against concurrent hostile filesystem mutation. See [security](security.md) before using untrusted templates.
