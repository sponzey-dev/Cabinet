import assert from "node:assert/strict";
import test from "node:test";

import {
  disableDesktopLocalRest,
  enableDesktopLocalRest,
  getDesktopLocalRestStatus,
  rotateDesktopLocalRest,
} from "../src/tauri_local_rest_transport.ts";

test("local REST transport invokes only explicit no-payload lifecycle commands", async () => {
  const calls: unknown[] = [];
  const invoke = async (command: string, args?: Record<string, unknown>) => {
    calls.push({ command, args });
    return command === "enable_desktop_local_rest" ? running("s".repeat(32)) : disabled();
  };

  assert.equal((await enableDesktopLocalRest(invoke))?.token, "s".repeat(32));
  assert.equal((await rotateDesktopLocalRest(invoke))?.token, undefined);
  assert.equal((await disableDesktopLocalRest(invoke))?.state, "disabled");
  assert.equal((await getDesktopLocalRestStatus(invoke))?.token, undefined);
  assert.deepEqual(calls, [
    { command: "enable_desktop_local_rest", args: undefined },
    { command: "rotate_desktop_local_rest", args: undefined },
    { command: "disable_desktop_local_rest", args: undefined },
    { command: "desktop_local_rest_status", args: undefined },
  ]);
});

test("local REST transport rejects a token from status or unsafe response fields", async () => {
  assert.equal(await getDesktopLocalRestStatus(async () => running("m".repeat(32))), undefined);
  assert.equal(await enableDesktopLocalRest(async () => ({ ...running("o".repeat(32)), path: "/Users/private" })), undefined);
});

function running(token?: string) {
  return { state: "running", endpoint: "http://127.0.0.1:43123", error: null, ...(token === undefined ? {} : { token }) };
}
function disabled() { return { state: "disabled", endpoint: null, error: null }; }
