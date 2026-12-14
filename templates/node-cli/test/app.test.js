import { strict as assert } from "node:assert";
import { test } from "node:test";
import { greeting } from "../src/index.js";

test("greets the supplied name", () => {
  assert.equal(greeting("Ada"), "Hello, Ada!");
});

test("trims whitespace", () => {
  assert.equal(greeting(" Ada "), "Hello, Ada!");
});

test("rejects an empty name", () => {
  assert.throws(() => greeting("  "), /must not be empty/);
});
