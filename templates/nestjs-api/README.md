# {{ project_name }}

AppModule registers HealthController, which serves GET /health. Set PORT to configure the listener. Run npm run build and node dist/main.js for the compiled service.

## Local development

```sh
npm install
npm run start
```

## Tests

```sh
npm test
```

GET /slug?title=First+Project returns a JSON slug. The services module handles title formatting. Missing or invalid titles receive HTTP 400.
