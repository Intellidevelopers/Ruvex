# {{ project_name }}

src/routes.rs contains the GET /health handler and its HTTP test. Set LISTEN_ADDR to change the default 127.0.0.1:3000 listener.

## Local development

```sh
cargo run
```

## Tests

```sh
cargo test
```

GET /slug/First%20Project returns first-project as plain text. The slug module handles formatting and rejects titles without ASCII letters or digits.

## Rust API features

Inside an Axum or Actix Web app created with the development CLI, preview and register a feature:

```sh
ruvex generate --feature daily-report --dry-run
ruvex generate --feature daily-report
cargo test
cargo run
```

In a second terminal, run `curl "http://127.0.0.1:3000/api/v1/daily-report/preview?title=Weekly+Summary"`. Expect `{"title":"Weekly Summary","slug":"weekly-summary"}`. The starter also provides `/api/v1/example/preview` with the same query.

Edit `src/features/feature_daily_report.rs` to implement your domain handlers. Axum nests a `Router` under the feature prefix. Actix Web mounts a `web::scope` and configures it with `web::ServiceConfig`. Both register modules in `src/features/mod.rs`. Keep the two Ruvex marker comments there for future generation. Older starters without this registry require manual integration.
