# {{ project_name }}

Express and TypeScript API for Node.js 22+. Run {{ package_manager }} install if dependencies were skipped, then {{ package_manager }} run dev. Set PORT in .env (default 3000). For a compiled server run {{ package_manager }} run build and {{ package_manager }} start.

GET /health checks availability. POST /api/v1/tasks accepts a JSON object with a title. GET /api/v1/tasks lists tasks. {% if database == "none" %}Tasks are kept in memory until the server exits.{% elif database == "mongodb" %}Tasks are saved in the tasks collection.{% else %}Tasks are saved in the tasks table. The configured PostgreSQL role needs permission to create it on first startup.{% endif %} Run {{ package_manager }} test for HTTP integration tests.

## Local setup

Install dependencies with `{{ package_manager }} install`. Copy `.env.example` to `.env` to override the defaults.
{% if database != "none" %}Start {{ database }} and set DATABASE_URL before starting the API. Startup verifies the connection.
{% endif %}{% if documentation == "swagger" %}Run `{{ package_manager }} run docs` for Swagger UI on http://127.0.0.1:8081.
{% elif documentation == "postman" %}Import postman.json into Postman and start the API on port 3000.
{% endif %}{% if docker %}For local development, {% if database == "postgresql" %}set POSTGRES_PASSWORD to a URL-safe password in .env, then {% endif %}run `docker compose up --build`. The API listens at http://localhost:3000. Run `docker compose down` to stop it. Build the image separately with `docker build -t {{ project_name }} .` and run with `docker run --env-file .env -p 3000:3000 {{ project_name }}`. Use a database address reachable from the container.
{% endif %}

## Modules

The server starts in `src/server.ts`. Application wiring lives in `src/app.ts`,
database and environment settings in `src/config/`, and HTTP error handling
in `src/shared/middleware/`. The module registry in `src/modules/index.ts` mounts each router under `/api/v1`. Each feature owns its files in `src/modules/`.

Run `ruvex generate --feature reports` from this directory to add a module.
Its example collection supports GET and POST at `/api/v1/reports`.
New modules start with an in-memory repository.

## License

ISC. See LICENSE.
