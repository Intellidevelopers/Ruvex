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
