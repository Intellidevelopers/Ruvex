# CLI reference

Run `ruvex --help` and `ruvex COMMAND --help` for argument details. `--offline`, `--no-interactive`, `--json`, `--quiet`, and `--verbose` are global flags. Quiet and verbose conflict. Not every combination has been integration-tested.

`ruvex` opens onboarding in an interactive terminal and prints brief usage otherwise. `ruvex list`, `ruvex search QUERY`, and `ruvex info TEMPLATE` inspect local and embedded templates. `ruvex create TEMPLATE PROJECT --output PATH` generates a project; use `--install` to set up dependencies for embedded projects, or use `--var KEY=VALUE`, `--force`, and `--run-hooks` as needed. `--force` preserves the previous directory in a backup. Hooks are individually approved, and `--skip-hooks` explicitly disables them. See [getting started](getting-started.md) for registry creation.

`ruvex template add PATH`, `list`, `validate PATH`, `remove NAME`, and `update NAME` manage registrations. Git sources require HTTPS; `--reference` selects a revision and `--pinned` prevents updates. Removal unregisters the template and does not delete the original source.

`ruvex registry add NAME URL`, `remove`, `list`, `browse`, `search` through the top-level command, `info`, `versions`, `categories`, and `download` support discovery. `register`, `login`, `logout`, `publish`, `publish-version`, and `report` use the account workflow described in [registry](registry.md). Credentials are never stored by the CLI.

`ruvex config show` displays preferences; `ruvex config reset` prompts, while `--yes` confirms reset non-interactively. `ruvex doctor` provides limited diagnostics. `ruvex update` checks a configured feed, and `ruvex update --install` installs a newer verified release. `ruvex completion SHELL` prints completions for supported Clap shells.


Use `ruvex registry browse NAME --limit 20 --offset 20 --category api --tag rust` to page through a filtered public catalog. Limit accepts 1–100 and offset accepts 0–100000. Doctor reports registry health by configured name and skips connectivity probes in offline mode.

The optional config.toml keys `cache_dir` and `template_dir` accept absolute directories. Git registrations and updates store new managed snapshots in template_dir, which defaults to the git subdirectory of the effective cache directory. Existing registrations keep their recorded paths. The interactive template chooser initially selects default_template when it is available.
Version history is newest first. Use `ruvex registry versions NAME TEMPLATE --limit 10 --offset 10` for subsequent pages. Creation and download request the exact pinned version.
