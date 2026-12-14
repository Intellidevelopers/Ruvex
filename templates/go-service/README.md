# {{ project_name }}

GET /health reports service availability. GET /slug?title=First+Project returns a URL slug. PORT configures the listener. routes.go wires HTTP handlers to the internal/text package.

## Local development

```sh
go mod tidy
go run .
```

## Tests

```sh
go test ./...
```

## Generate a service

```sh
ruvex generate --service daily-report --dry-run
ruvex generate --service daily-report
```

Customize `internal/services/daily_report_service.go`. Start the app with `go run .` and request `GET /api/v1/daily-report`. The starter response is `{"service":"daily-report"}`.
