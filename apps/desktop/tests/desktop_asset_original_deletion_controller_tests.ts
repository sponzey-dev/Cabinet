import assert from "node:assert/strict";
import test from "node:test";
import { createDesktopAssetSnapshot, selectDesktopAsset, requestDesktopAssetLoad, loadDesktopWorkspaceAssets, visibleDesktopAssets, type DesktopAssetSurfaceSnapshot } from "../src/desktop_asset_controller.ts";
import { requestOriginalDeletionPreview, loadOriginalDeletionPreview, confirmOriginalDeletion, executeOriginalDeletion, mergeOriginalDeletionResult, cancelOriginalDeletion } from "../src/desktop_asset_original_deletion_controller.ts";
import { OriginalAssetDeletionTransportError, type DesktopAssetOriginalDeletionClient } from "../src/tauri_asset_original_deletion_transport.ts";

const preview = Object.freeze({ fileName: "자료.png", expectedAssetVersion: 3, canDelete: true, documentReferences: 0, canvasReferences: 0 });
function selected(): DesktopAssetSurfaceSnapshot {
  return { ...createDesktopAssetSnapshot("workspace-1"), state: "Ready", scope: "Workspace", selectedAssetId: "asset-1",
    page: { queryName: "list-workspace-assets", workspaceId: "workspace-1", assets: [
      { assetId: "asset-1", fileName: "자료.png", label: "자료", mediaType: "image/png", byteSize: 8, status: "ready" },
      { assetId: "asset-2", fileName: "다른.png", label: "다른", mediaType: "image/png", byteSize: 8, status: "ready" },
    ] }, detailState: "Ready", previewState: "Ready", query: "", mediaFilter: "all" };
}
function fake(overrides: Partial<DesktopAssetOriginalDeletionClient> = {}): DesktopAssetOriginalDeletionClient {
  return { async preview() { return preview; }, async deleteOriginal() { return { replayed: false }; }, ...overrides };
}

test("preview never executes a command and blocked eligibility cannot be confirmed", async () => {
  let commands = 0;
  const client = fake({ async preview() { return { ...preview, canDelete: false, canvasReferences: 1 }; },
    async deleteOriginal() { commands++; return { replayed: false }; } });
  const initial = selected();
  assert.equal(confirmOriginalDeletion(initial, () => "op"), initial);
  const loading = requestOriginalDeletionPreview(initial);
  assert.equal(loading.originalDeletion?.phase, "Previewing");
  const blocked = await loadOriginalDeletionPreview(client, loading);
  assert.equal(blocked.originalDeletion?.phase, "BlockedReferenced");
  assert.equal(confirmOriginalDeletion(blocked, () => "op"), blocked);
  await executeOriginalDeletion(client, blocked);
  assert.equal(commands, 0);
  assert.equal(blocked.selectedAssetId, initial.selectedAssetId);
});

test("explicit confirmation applies exact version and clears only after completion", async () => {
  let received: unknown;
  let resolve!: (value: { replayed: boolean }) => void;
  const client = fake({ async deleteOriginal(request) { received = request; return await new Promise(r => { resolve = r; }); } });
  const loading = requestOriginalDeletionPreview(selected());
  const ready = mergeOriginalDeletionResult(loading, await loadOriginalDeletionPreview(client, loading));
  await executeOriginalDeletion(client, ready);
  assert.equal(received, undefined, "no command before explicit confirmation");
  const applying = confirmOriginalDeletion(ready, () => "delete-op");
  assert.equal(applying.originalDeletion?.phase, "Applying");
  assert.equal(applying.selectedAssetId, "asset-1");
  const pending = executeOriginalDeletion(client, applying);
  assert.deepEqual(received, { workspaceId: "workspace-1", assetId: "asset-1", expectedAssetVersion: 3, operationId: "delete-op" });
  assert.equal(applying.selectedAssetId, "asset-1");
  resolve({ replayed: false });
  const completed = mergeOriginalDeletionResult(applying, await pending);
  assert.equal(completed.originalDeletion?.phase, "Completed");
  assert.equal(completed.selectedAssetId, undefined);
  assert.equal(completed.detailState, "Idle");
  assert.equal(completed.previewState, "Idle");
});

test("failure preserves context and retry retains operation identity and version", async () => {
  let attempts = 0; const requests: unknown[] = [];
  const client = fake({ async deleteOriginal(request) { requests.push(request); if (++attempts === 1)
    throw new OriginalAssetDeletionTransportError("asset_original_delete.recovery_required", "RecoveryRequired", true);
    return { replayed: true }; } });
  const loading = requestOriginalDeletionPreview(selected());
  const ready = mergeOriginalDeletionResult(loading, await loadOriginalDeletionPreview(client, loading));
  const applying = confirmOriginalDeletion(ready, () => "same-op");
  const failed = mergeOriginalDeletionResult(applying, await executeOriginalDeletion(client, applying));
  assert.equal(failed.originalDeletion?.phase, "RecoveryRequired");
  assert.equal(failed.selectedAssetId, "asset-1");
  assert.equal(failed.scope, "Workspace");
  const retry = confirmOriginalDeletion(failed, () => { throw new Error("must not mint a new operation"); });
  const completed = mergeOriginalDeletionResult(retry, await executeOriginalDeletion(client, retry));
  assert.equal(completed.originalDeletion?.phase, "Completed");
  assert.deepEqual(requests, [requests[0], requests[0]]);
});

test("selection change and cancel discard stale preview responses without ABA reuse", async () => {
  const loading = requestOriginalDeletionPreview(selected());
  const old = await loadOriginalDeletionPreview(fake(), loading);
  const changed = selectDesktopAsset(loading, "asset-2");
  assert.equal(mergeOriginalDeletionResult(changed, old), changed);
  const cancelled = cancelOriginalDeletion(loading);
  const restarted = requestOriginalDeletionPreview(cancelled);
  assert.notEqual(restarted.originalDeletion?.generation, loading.originalDeletion?.generation);
  assert.equal(mergeOriginalDeletionResult(restarted, old), restarted);
});

test("switching away and back cannot revive the previous selection's preview", async () => {
  const loading = requestOriginalDeletionPreview(selected());
  const old = await loadOriginalDeletionPreview(fake(), loading);
  const back = selectDesktopAsset(selectDesktopAsset(loading, "asset-2"), "asset-1");
  assert.equal(back.originalDeletion, undefined);
  assert.equal(mergeOriginalDeletionResult(back, old), back);
});

test("stale completed response does not clear a new selection or changed route context", async () => {
  const loading = requestOriginalDeletionPreview(selected());
  const ready = mergeOriginalDeletionResult(loading, await loadOriginalDeletionPreview(fake(), loading));
  const applying = confirmOriginalDeletion(ready, () => "op");
  const completed = await executeOriginalDeletion(fake(), applying);
  const changed = selectDesktopAsset(applying, "asset-2");
  assert.equal(mergeOriginalDeletionResult(changed, completed), changed);
  const route = { ...applying, scope: "Document" as const, documentId: "another-doc", generation: applying.generation + 1 };
  assert.equal(mergeOriginalDeletionResult(route, completed), route);
});

test("conflict requires a new preview and unexpected errors retain retryable exact request", async () => {
  const loading = requestOriginalDeletionPreview(selected());
  const ready = mergeOriginalDeletionResult(loading, await loadOriginalDeletionPreview(fake(), loading));
  const applying = confirmOriginalDeletion(ready, () => "op");
  const conflict = mergeOriginalDeletionResult(applying, await executeOriginalDeletion(fake({ async deleteOriginal() {
    throw new OriginalAssetDeletionTransportError("asset_original_delete.version_conflict", "Conflict", false);
  } }), applying));
  assert.equal(confirmOriginalDeletion(conflict, () => "different-op"), conflict);
  assert.equal(conflict.selectedAssetId, "asset-1");
  const unknown = mergeOriginalDeletionResult(applying, await executeOriginalDeletion(fake({ async deleteOriginal() {
    throw new Error("/private/sensitive-data");
  } }), applying));
  assert.equal(unknown.originalDeletion?.phase, "RecoveryRequired");
  assert.equal(unknown.originalDeletion?.command, applying.originalDeletion?.command);
  assert.equal(unknown.detailState, "Ready"); assert.equal(unknown.previewState, "Ready");
  assert.equal(JSON.stringify(unknown).includes("sensitive-data"), false);
  assert.equal(cancelOriginalDeletion(applying), applying);
});

test("old pending or recovery context cannot lock a newly loaded route", async () => {
  const loading = requestOriginalDeletionPreview(selected());
  const ready = mergeOriginalDeletionResult(loading, await loadOriginalDeletionPreview(fake(), loading));
  const applying = confirmOriginalDeletion(ready, () => "op");
  for (const phase of ["Applying", "RecoveryRequired"] as const) {
    const changed = { ...applying, scope: "Document" as const, documentId: "another-document",
      generation: applying.generation + 1, originalDeletion: { ...applying.originalDeletion!, phase } };
    const requested = requestOriginalDeletionPreview(changed);
    assert.notEqual(requested, changed);
    assert.equal(requested.originalDeletion?.phase, "Previewing");
    assert.equal(requested.originalDeletion?.context.documentId, "another-document");
  }
});

test("completed deletion refreshes from authoritative metadata while preserving search and media filter", async () => {
  const initial = { ...selected(), query: "다른", mediaFilter: "image" as const };
  const loading = requestOriginalDeletionPreview(initial);
  const ready = mergeOriginalDeletionResult(loading, await loadOriginalDeletionPreview(fake(), loading));
  const applying = confirmOriginalDeletion(ready, () => "op");
  const completed = mergeOriginalDeletionResult(applying, await executeOriginalDeletion(fake(), applying));
  assert.equal(completed.selectedAssetId, undefined);
  assert.equal(completed.page, initial.page, "completion does not invent an authoritative page");
  let received: unknown;
  const refreshed = await loadDesktopWorkspaceAssets({ async listWorkspaceAssets(request) {
    received = request;
    return { workspaceId: "workspace-1", assets: [initial.page!.assets[1]!] };
  } }, requestDesktopAssetLoad(completed, undefined));
  assert.deepEqual(received, { workspaceId: "workspace-1", limit: 200 });
  assert.equal(refreshed.query, initial.query); assert.equal(refreshed.mediaFilter, initial.mediaFilter);
  assert.deepEqual(visibleDesktopAssets(refreshed).map(asset => asset.assetId), ["asset-2"]);
  assert.equal(refreshed.selectedAssetId, undefined, "verified deletion keeps the cleared selection after authoritative refresh");
  assert.equal(refreshed.originalDeletion, undefined);
});
