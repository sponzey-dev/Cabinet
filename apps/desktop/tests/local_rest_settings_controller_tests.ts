import assert from "node:assert/strict";
import test from "node:test";
import { applyLocalRestConnection, applyLocalRestCopyStatus, createLocalRestSettingsState, clearLocalRestToken } from "../src/local_rest_settings_controller.ts";

test("local REST token exists only for the immediate enable or rotate result", () => {
  const initial = createLocalRestSettingsState();
  const enabled = applyLocalRestConnection(initial, { state: "running", endpoint: "http://127.0.0.1:43123", token: "a".repeat(32) }, "enable");
  assert.equal(enabled.token, "a".repeat(32));
  const refreshed = applyLocalRestConnection(enabled, { state: "running", endpoint: "http://127.0.0.1:43123" }, "status");
  assert.equal(refreshed.token, undefined);
  assert.equal(clearLocalRestToken(refreshed).token, undefined);
});

test("copy feedback does not create a new token exposure and hide clears its feedback", () => {
  const revealed = applyLocalRestConnection(createLocalRestSettingsState(), {
    state: "running", endpoint: "http://127.0.0.1:43123", token: "a".repeat(32),
  }, "enable");
  const failedCopy = applyLocalRestCopyStatus(revealed, "failed");
  assert.equal(failedCopy.token, revealed.token);
  assert.deepEqual(clearLocalRestToken(failedCopy), { state: "running", endpoint: "http://127.0.0.1:43123" });
});

test("bind failure cannot retain an endpoint or a previously revealed token", () => {
  const revealed = applyLocalRestConnection(createLocalRestSettingsState(), {
    state: "running", endpoint: "http://127.0.0.1:43123", token: "a".repeat(32),
  }, "enable");
  const failed = applyLocalRestConnection(revealed, { state: "failed", error: "bind_failed" }, "status");
  assert.deepEqual(failed, { state: "failed", error: "bind_failed" });
});
