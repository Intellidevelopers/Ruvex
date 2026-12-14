# {{ project_name }}

AppModule imports HealthModule, which registers HealthController, which serves GET /health. Set PORT to configure the listener. Run {{ package_manager }} run build and node dist/main.js for the compiled service.

## Local development

```sh
{{ package_manager }} install
{{ package_manager }} run start
```

## Tests

```sh
{{ package_manager }} test
```

GET /slug?title=First+Project returns a JSON slug. The services module handles title formatting. Missing or invalid titles receive HTTP 400.

## Local setup

Install dependencies with `{{ package_manager }} install`. Copy `.env.example` to `.env` to override the defaults.
{% if database != "none" %}Start {{ database }} and set DATABASE_URL before starting the API. Startup verifies the connection.
{% endif %}{% if documentation == "swagger" %}Run `{{ package_manager }} run docs` for Swagger UI on http://127.0.0.1:8081.
{% elif documentation == "postman" %}Import postman.json into Postman and start the API on port 3000.
{% endif %}{% if docker %}For local development, {% if database == "postgresql" %}set POSTGRES_PASSWORD to a URL-safe password in .env, then {% endif %}run `docker compose up --build`. The API listens at http://localhost:3000. Run `docker compose down` to stop it. Build the image separately with `docker build -t {{ project_name }} .` and run with `docker run --env-file .env -p 3000:3000 {{ project_name }}`. Use a database address reachable from the container.
{% endif %}

## Feature modules

The root AppModule imports each feature module. Run `ruvex generate --feature reports` to add a decorated controller and injectable service serving GET and POST at `/api/v1/reports`. Records are held in memory.
