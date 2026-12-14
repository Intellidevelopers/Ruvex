# {{ project_name }}

GET /health reports availability. GET /slug?title=First+Project returns a URL slug. The `internal/api` package registers routes, `internal/features/core` owns the starter handlers, and `internal/text` contains the slug formatter. Set LISTEN_ADDR to configure the listener.

## Local development

```sh
go mod tidy
go run .
```

## Tests

```sh
go test ./...
```

## Add a feature

Run `ruvex generate --feature daily-report --dry-run` to preview the files, then repeat without `--dry-run`. The router registers the new `internal/features/dailyreport` package under `/api/v1/daily-report`. Run `go test ./...`, start the app, and request `/api/v1/daily-report/preview?title=Weekly+Summary`.
