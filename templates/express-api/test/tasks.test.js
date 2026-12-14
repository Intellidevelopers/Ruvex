import test from "node:test";
import assert from "node:assert/strict";
import { once } from "node:events";
import { createApp } from "../dist/app.js";

test("tasks API validates, creates and lists tasks", async (t) => {
  const server = createApp().listen(0, "127.0.0.1");
  t.after(() => new Promise(resolve => server.close(resolve)));
  await once(server, "listening");
  const url = "http://127.0.0.1:" + server.address().port + "/api/v1/tasks";
  const post = (body) => fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body,
  });
  assert.equal((await post("{")).status, 400);
  assert.equal((await post("{}")).status, 400);
  const reply = await post(JSON.stringify({ title: "First task" }));
  assert.equal(reply.status, 201);
  const task = await reply.json();
  assert.equal(task.title, "First task");
  assert.deepEqual(await (await fetch(url)).json(), [task]);
});
