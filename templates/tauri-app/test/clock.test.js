import assert from "node:assert/strict";
import test from "node:test";
import { formatTime } from "../src/clock.js";

test("formats the requested local time", () => {
  const date = new Date(2026, 0, 1, 12, 34, 56);
  assert.equal(formatTime(date), date.toLocaleTimeString());
});
