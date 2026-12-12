# {{ project_name }}

src/app.ts builds the server and src/routes/health.ts registers GET /health. HOST and PORT configure the listener. Run npm run build and node dist/index.js for the compiled service.

## Local development

```sh
npm install
npm run dev
```

## Tests

```sh
npm test
```

GET /slug?title=First+Project returns a JSON slug. The services module handles title formatting. Missing or invalid titles receive HTTP 400.
