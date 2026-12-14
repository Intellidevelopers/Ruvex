import assert from "node:assert/strict";
import test from "node:test";
import { increment } from "../app/counter/_components/increment.mjs";

test("increments the displayed count", () => {
  assert.equal(increment(0), 1);
  assert.equal(increment(1), 2);
});
