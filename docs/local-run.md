# Run Ruvex locally

From the repository root, run `cargo build --locked --workspace`. Run `cargo run --locked -p ruvex-cli --` in a terminal for the welcome menu, or run `cargo run --locked -p ruvex-cli -- list --offline` to see built-in templates. Create a sample with `cargo run --locked -p ruvex-cli -- create rust-cli my-project --no-interactive`.

To run the registry, start a local MongoDB instance or provide an Atlas URI through the `MONGODB_URI` environment variable. Choose an isolated database with `MONGODB_DATABASE`. First verify connectivity with `cargo run --locked -p ruvex-registry-server --bin ruvex-mongo-check -- --ping-only`. Then run `cargo run --locked -p ruvex-registry-server --bin ruvex-registry-server` in a separate terminal. Visit `http://127.0.0.1:8080/api/v1/health` to check readiness. Add the endpoint with `ruvex registry add local http://127.0.0.1:8080` and browse with `ruvex registry browse local`.

If startup fails, check that the URI is available to the registry process, the MongoDB user can access the selected database, and port 8080 is free. Set `RUVEX_REGISTRY_BIND` to another loopback port if needed. The registry has its own MongoDB database and does not modify any PostgreSQL database.

### Generate and run a Node.js API

With Node.js 22+ and npm on PATH, run the following in PowerShell from the Ruvex workspace.

```powershell
.\target\debug\ruvex.exe create express-api my-api --install
cd my-api
npm test
npm run dev
```

Open http://localhost:3000/health. The Express starter includes a working tasks API, separate routes, controllers, models and middleware, and local environment files. Interactive creation offers to install dependencies. For offline scaffolding, omit `--install` and run `npm install` later in the generated directory.
