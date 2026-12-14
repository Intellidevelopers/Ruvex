const http = require("node:http");
const fs = require("node:fs");
const path = require("node:path");
const assets = require("swagger-ui-dist").getAbsoluteFSPath();

const files = new Map([
  ["/swagger-ui.css", [path.join(assets, "swagger-ui.css"), "text/css"]],
  ["/swagger-ui-bundle.js", [path.join(assets, "swagger-ui-bundle.js"), "text/javascript"]],
  ["/openapi.json", [path.join(__dirname, "openapi.json"), "application/json"]],
]);

http.createServer((request, response) => {
  if (request.url === "/") {
    response.setHeader("Content-Type", "text/html");
    response.end(`<!doctype html><title>API documentation</title>
<link rel="stylesheet" href="/swagger-ui.css"><div id="swagger"></div>
<script src="/swagger-ui-bundle.js"></script>
<script>SwaggerUIBundle({url: "/openapi.json", dom_id: "#swagger", supportedSubmitMethods: []});</script>`);
    return;
  }
  const file = files.get(request.url);
  if (!file) {
    response.writeHead(404).end();
    return;
  }
  response.setHeader("Content-Type", file[1]);
  fs.createReadStream(file[0]).pipe(response);
}).listen(8081, "127.0.0.1", () => {
  console.log("Swagger UI: http://127.0.0.1:8081");
});
