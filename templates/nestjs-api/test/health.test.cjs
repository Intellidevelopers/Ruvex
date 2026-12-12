require("reflect-metadata");
const assert = require("node:assert/strict");
const test = require("node:test");
const { NestFactory } = require("@nestjs/core");
const { AppModule } = require("../dist/app.module.js");

test("GET /health reports availability", async (t) => {
  const app = await NestFactory.create(AppModule, { logger: false });
  t.after(() => app.close());
  await app.listen(0, "127.0.0.1");
  const response = await fetch((await app.getUrl()) + "/health");
  assert.equal(response.status, 200);
  assert.deepEqual(await response.json(), { status: "ok" });
  const slug = await fetch((await app.getUrl()) + "/slug?title=First+Project");
  assert.deepEqual(await slug.json(), { slug: "first-project" });
  const invalid = await fetch((await app.getUrl()) + "/slug");
  assert.equal(invalid.status, 400);
});
