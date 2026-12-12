import assert from "node:assert/strict";
import test from "node:test";
import { createApp } from "../dist/app.js";

test("GET /health reports availability", async (t) => {
  const app = createApp();
  t.after(() => app.close());
  const response = await app.inject({ method: "GET", url: "/health" });
  assert.equal(response.statusCode, 200);
  assert.deepEqual(response.json(), { status: "ok" });
  const slug = await app.inject({ method: "GET", url: "/slug?title=First+Project" });
  assert.deepEqual(slug.json(), { slug: "first-project" });
  const invalid = await app.inject({ method: "GET", url: "/slug" });
  assert.equal(invalid.statusCode, 400);
});
