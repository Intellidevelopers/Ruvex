# {{ project_name }}

GET /health reports availability. GET /slug?title=First+Project returns a URL slug. The internal/api package handles requests and internal/text contains the slug formatter. Set LISTEN_ADDR to configure the listener.

## Local development

```sh
go mod tidy
go run .
```

## Tests

```sh
go test ./...
```
