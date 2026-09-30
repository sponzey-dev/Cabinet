import assert from "node:assert/strict";
import test from "node:test";

import { copyLocalRestClientValue } from "../src/local_rest_client_copy.ts";

test("copy writes only an explicit running endpoint or immediate token without clipboard reads", async () => {
  const writes: string[] = [];
  const writer = { writeText: async (value: string) => { writes.push(value); return true; } };
  const state = { state: "running", endpoint: "http://127.0.0.1:43123", token: "a".repeat(32) } as const;

  assert.equal(await copyLocalRestClientValue(state, "endpoint", writer), "copied");
  assert.equal(await copyLocalRestClientValue(state, "token", writer), "copied");
  assert.deepEqual(writes, [state.endpoint, state.token]);
});

test("copy fails closed for a missing immediate value or write failure", async () => {
  const writes: string[] = [];
  const writer = { writeText: async (value: string) => { writes.push(value); return false; } };
  assert.equal(await copyLocalRestClientValue({ state: "disabled" }, "endpoint", writer), "failed");
  assert.equal(await copyLocalRestClientValue({ state: "running", endpoint: "http://127.0.0.1:43123" }, "token", writer), "failed");
  assert.equal(await copyLocalRestClientValue({ state: "running", endpoint: "http://127.0.0.1:43123" }, "endpoint", writer), "failed");
  assert.deepEqual(writes, ["http://127.0.0.1:43123"]);
});
