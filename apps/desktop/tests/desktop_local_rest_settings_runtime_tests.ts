import assert from "node:assert/strict";
import test from "node:test";

import { executeLocalRestSettingsAction } from "../src/desktop_local_rest_settings_runtime.ts";
import { applyLocalRestConnection, createLocalRestSettingsState } from "../src/local_rest_settings_controller.ts";

const token = "t".repeat(32);

test("Settings lifecycle actions use only typed local REST commands and preserve a token only for explicit reveal", async () => {
  const calls: string[] = [];
  const invoke = async (command: string) => {
    calls.push(command);
    if (command === "enable_desktop_local_rest") return { state: "running", endpoint: "http://127.0.0.1:43123", token };
    return { state: "running", endpoint: "http://127.0.0.1:43123" };
  };

  const enabled = await executeLocalRestSettingsAction(createLocalRestSettingsState(), invoke, "enable");
  const status = await executeLocalRestSettingsAction(enabled, invoke, "status");
  const disabled = await executeLocalRestSettingsAction(status, invoke, "disable");

  assert.deepEqual(calls, ["enable_desktop_local_rest", "desktop_local_rest_status", "disable_desktop_local_rest"]);
  assert.equal(enabled.token, token);
  assert.equal(status.token, undefined);
  assert.equal(disabled.token, undefined);
});

test("Settings lifecycle fails closed when typed transport rejects a response", async () => {
  const previous = applyLocalRestConnection(
    createLocalRestSettingsState(),
    { state: "running", endpoint: "http://127.0.0.1:43123", token },
    "enable",
  );

  const result = await executeLocalRestSettingsAction(previous, async () => ({ state: "running", endpoint: "http://localhost:43123" }), "rotate");

  assert.deepEqual(result, { state: "failed", error: "connection_unavailable" });
});
