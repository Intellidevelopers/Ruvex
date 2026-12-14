# {{ project_name }}

Import the public greet function from this crate. The implementation lives in src/greeting.rs and src/lib.rs defines the public API.

## Local development

```sh
cargo test
```

## Tests

```sh
cargo test
```

## Generate a module

```sh
ruvex generate --module daily-report --dry-run
ruvex generate --module daily-report
```

The generator exports `modules::daily_report` from the library. Customize `src/modules/daily_report.rs`, then run `cargo test`.
