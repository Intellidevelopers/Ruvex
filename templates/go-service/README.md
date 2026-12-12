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
