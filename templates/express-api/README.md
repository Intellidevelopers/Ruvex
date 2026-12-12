# {{ project_name }}

Express and TypeScript API for Node.js 22+. Run npm install if dependencies were skipped, then npm run dev. Set PORT in .env (default 3000). For a compiled server run npm run build and npm start.

GET /health checks availability. POST /api/tasks accepts a JSON object with a title. GET /api/tasks lists tasks. The example model stores tasks in memory for the lifetime of the process. Run npm test for HTTP integration tests.
