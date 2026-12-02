import assert from "node:assert/strict";
import test from "node:test";
import { createTauriAssetOriginalDeletionTransport, OriginalAssetDeletionTransportError } from "../src/tauri_asset_original_deletion_transport.ts";

const identity = { workspaceId: "workspace-1", assetId: "a".repeat(64) };
const command = { ...identity, expectedAssetVersion: 1, operationId: "delete-op" };
const ready = { ok: true, status: "PreviewReady", data: { fileName: "자료.png", expectedAssetVersion: 1,
  canDelete: true, documentReferences: 0, canvasReferences: 0 }, errorCode: null, retryable: false };
const completed = { ok: true, status: "Completed", replayed: false, errorCode: null, retryable: false };

test("original deletion transport separates preview and exact idempotent command", async () => {
  const received: unknown[] = [];
  const client = createTauriAssetOriginalDeletionTransport(async (name, args) => {
    received.push({ name, args });
    return name === "preview_desktop_asset_original_deletion" ? ready : completed;
  });
  assert.deepEqual(await client.preview(identity), ready.data);
  assert.deepEqual(await client.deleteOriginal(command), { replayed: false });
  assert.deepEqual(received, [
    { name: "preview_desktop_asset_original_deletion", args: { request: identity } },
    { name: "delete_desktop_asset_original", args: { request: command } },
  ]);
});

test("backend blocked eligibility remains advisory without client reference inference", async () => {
  const client = createTauriAssetOriginalDeletionTransport(async () => ({ ...ready, status: "BlockedReferenced",
    data: { ...ready.data, canDelete: false, canvasReferences: 1 } }));
  assert.equal((await client.preview(identity)).canDelete, false);
});

test("deletion errors preserve stable recovery and retry states without raw details", async () => {
  for (const [status, code, retryable] of [
    ["Conflict", "asset_original_delete.version_conflict", false],
    ["BlockedReferenced", "asset_original_delete.still_referenced", false],
    ["RecoveryRequired", "asset_original_delete.recovery_required", true],
    ["Busy", "workspace_mutation_claim.conflict", true],
  ] as const) {
    const client = createTauriAssetOriginalDeletionTransport(async () => ({ ok: false, status, replayed: false, errorCode: code, retryable }));
    await assert.rejects(() => client.deleteOriginal(command), (error: unknown) => {
      assert.ok(error instanceof OriginalAssetDeletionTransportError);
      assert.equal(error.code, code); assert.equal(error.status, status); assert.equal(error.retryable, retryable);
      return true;
    });
  }
});

test("malformed preview and command replies never become deletion success", async () => {
  for (const response of [
    { ...ready, data: { ...ready.data, expectedAssetVersion: 0 } },
    { ...ready, data: { ...ready.data, canvasReferences: -1 } },
    { ...ready, data: { ...ready.data, canDelete: "true" } },
    { ...ready, data: { ...ready.data, path: "/private/original" } },
  ]) {
    await assert.rejects(() => createTauriAssetOriginalDeletionTransport(async () => response).preview(identity),
      (e: unknown) => e instanceof OriginalAssetDeletionTransportError && e.code === "COMMAND_BRIDGE_FAILED");
  }
  for (const response of [{ ...completed, status: "Failed" }, { ...completed, replayed: "false" },
    { ...completed, errorCode: "asset_original_delete.recovery_required" }, { ...completed, path: "/private/original" }]) {
    await assert.rejects(() => createTauriAssetOriginalDeletionTransport(async () => response).deleteOriginal(command),
      (e: unknown) => e instanceof OriginalAssetDeletionTransportError && e.code === "COMMAND_BRIDGE_FAILED");
  }
});

test("invoke failure hides raw details and keeps command uncertainty retryable", async () => {
  const client = createTauriAssetOriginalDeletionTransport(async () => { throw new Error("/private/secret original id"); });
  await assert.rejects(() => client.deleteOriginal(command), (e: unknown) => {
    assert.ok(e instanceof OriginalAssetDeletionTransportError);
    assert.equal(e.code, "COMMAND_BRIDGE_FAILED"); assert.equal(e.status, "RecoveryRequired"); assert.equal(e.retryable, true);
    assert.equal(String(e).includes("/private"), false); return true;
  });
});

test("invalid command inputs fail before invoke and preserve operation identity on retries", async () => {
  const requests: unknown[] = [];
  const client = createTauriAssetOriginalDeletionTransport(async (_name, args) => {
    requests.push(args);
    return { ...completed, replayed: true };
  });
  for (const request of [null, { ...command, expectedAssetVersion: 0 }, { ...command, expectedAssetVersion: 0x1_0000_0000 },
    { ...command, expectedAssetVersion: NaN }, { ...command, assetId: "invalid" }, { ...command, operationId: "" }]) {
    await assert.rejects(() => client.deleteOriginal(request as typeof command),
      (e: unknown) => e instanceof OriginalAssetDeletionTransportError && e.code === "asset_original_delete.invalid_input");
  }
  assert.equal(requests.length, 0);
  assert.equal((await client.deleteOriginal(command)).replayed, true);
  await client.deleteOriginal(command);
  assert.deepEqual(requests, [{ request: command }, { request: command }]);
});

test("unknown raw backend details never enter transport error text", async () => {
  const client = createTauriAssetOriginalDeletionTransport(async () => ({
    ok: false, status: "Failed", replayed: false, errorCode: "/private/sensitive-original", retryable: false,
  }));
  await assert.rejects(() => client.deleteOriginal(command), (e: unknown) => {
    assert.ok(e instanceof OriginalAssetDeletionTransportError);
    assert.equal(e.code, "COMMAND_BRIDGE_FAILED");
    assert.equal(String(e).includes("sensitive-original"), false);
    return true;
  });
});
