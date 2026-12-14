# {{ project_name }}

The executable handles arguments and exit codes in src/main.rs. Greeting validation and formatting live in src/greeting.rs.

## Local development

```sh
cargo run
cargo test
```

## Tests

```sh
cargo test
```

## Add a subcommand

From the project root, run:

```sh
ruvex generate --subcommand daily-report --dry-run
ruvex generate --subcommand daily-report
cargo run -- daily-report Ada
```

The starter handler prints `Hello, Ada!`. Edit `src/commands/cmd_daily_report.rs` to implement your command. Keep the registration markers for future generation.
