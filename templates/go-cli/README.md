# {{ project_name }}

Run go run . -name Ada to greet a user. The command handler parses flags with a flag.FlagSet and greeting.go formats the greeting.

## Local development

```sh
go test ./...
go run .
```

## Tests

```sh
go test ./...
```

## Add a subcommand

From the project root, run:

```sh
ruvex generate --subcommand daily-report --dry-run
ruvex generate --subcommand daily-report
go run . daily-report -name Ada
```

The starter handler prints `Hello, Ada!`. Edit `cmd_daily_report_command.go` to implement your command. Keep the registration markers for future generation.
