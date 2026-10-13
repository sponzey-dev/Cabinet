import assert from "node:assert/strict";
import test from "node:test";
import { readFile } from "node:fs/promises";
import { preparePackagedUnusedAssetFixture } from "../src/packaged_unused_asset_fixture.ts";
import { applyDesktopAssetResult, createDesktopAssetSnapshot } from "../src/desktop_asset_controller.ts";

const unused = "a".repeat(64), preserved = "b".repeat(64);
test("verified deletion refresh retains cleared selection without changing normal initial selection", () => {
  const initial = createDesktopAssetSnapshot("workspace-1");
  const page = { queryName: "list-workspace-assets" as const, workspaceId: "workspace-1",
    assets: [{ assetId: preserved, fileName: "keep.png", label: "Keep", mediaType: "image/png", byteSize: 8, status: "available" }] };
  const completed = { ...initial, state: "Loading" as const, scope: "Workspace" as const, generation: 2,
    deletionGeneration: 1, selectedAssetId: undefined, originalDeletion: { phase: "Completed" as const, generation: 1,
      context: { workspaceId: "workspace-1", assetId: unused, scope: "Workspace" as const, generation: 1 } } };
  assert.equal(applyDesktopAssetResult(completed, 2, page).selectedAssetId, undefined);
  assert.equal(applyDesktopAssetResult({ ...completed, originalDeletion: undefined }, 2, page).selectedAssetId, preserved);
  assert.equal(applyDesktopAssetResult({ ...completed, deletionGeneration: 2 }, 2, page).selectedAssetId, preserved);
});
async function fixture(mode = "success", reportProjectionResult: (stage: string) => Promise<void> = async () => {}) {
  const calls: { name: string; request: unknown }[] = [];
  let reads = 0;
  const result = await preparePackagedUnusedAssetFixture({
    async importInlineImage(request) { calls.push({ name: "import", request }); return { operationId: "seed", state: "selected", retryable: false, repairRequired: false }; },
    async getImportStatus(request) { calls.push({ name: "status", request }); return { operationId: "seed", state: mode === "import-failed" ? "conflict" : "completed",
      assetId: mode === "same-asset" ? preserved : unused, retryable: false, repairRequired: false }; },
    async unlink(request) { calls.push({ name: "unlink", request }); return { delta: "unlinked", outcome: "fresh", revisionNumber: 3 }; },
  }, { async getCurrentDocument() { reads++; return { workspaceId: "workspace-1", documentId: "doc-1", title: "Keep title",
    body: mode === "body-drift" && reads > 1 ? "changed" : "Keep body", versionId: `v${reads}`, path: "keep.md", revisionNumber: reads }; } },
  "doc-1", preserved, "seed", async () => {}, {
    async requestReindex() { calls.push({ name: "reindex", request: undefined }); return { enqueuedCount: 1, resetCount: 0, alreadyActiveCount: 0 }; },
    async runWorker() { calls.push({ name: "worker", request: undefined }); return { readyCount: 1, retryScheduledCount: 0, failedCount: 0 }; },
    async getFreshness() { calls.push({ name: "freshness", request: undefined }); return { state: mode === "stale" ? "stale" as const : "ready" as const, currentVersionId: `v${reads}`, projections: [] }; },
  }, reportProjectionResult);
  return { result, calls, reads };
}
test("unused fixture imports once, polls same operation, unlinks exact readback version and preserves body", async () => {
  const result = await fixture();
  assert.equal(result.result, unused); assert.equal(result.reads, 3);
  assert.deepEqual(result.calls.map(c => c.name), ["import", "status", "reindex", "worker", "freshness", "unlink", "reindex", "worker", "freshness"]);
  assert.equal((result.calls[0].request as any).expectedCurrentVersionToken, "v1");
  assert.equal((result.calls[1].request as any).operationId, "seed");
  assert.equal((result.calls[5].request as any).expectedCurrentVersionToken, "v2");
  assert.equal((result.calls[5].request as any).assetId, unused);
});
test("fixture rejects failed import, preserved identity reuse and document body drift", async () => {
  for (const mode of ["import-failed", "same-asset", "body-drift", "stale"]) await assert.rejects(fixture(mode));
});
test("fixture projection diagnosis reports a fixed category without version values", async () => {
  const stages: string[] = [];
  await assert.rejects(fixture("stale", async stage => { stages.push(stage); }));
  assert.deepEqual(stages, ["unused-projection-sync-readback-not-ready"]);
});
test("existing actual asset workflow prepares a separate fixture then deletes it through UI acceptance", async () => {
  const source = await readFile(new URL("../src/packaged_ui_smoke.ts", import.meta.url), "utf8");
  const workflow = source.slice(source.indexOf("async function runAssetActionWorkflow("), source.indexOf("async function verifyPackagedAssetInspectorGeometry("));
  assert.match(workflow, /await preparePackagedUnusedAssetFixture\(/);
  assert.match(workflow, /await verifyPackagedUnusedAssetDeletion\(invoke, document, unusedAssetId, assetId, delay, timeout, true\)/);
  const reselect = 'click(document, `[data-action="select-asset"][data-asset-id="${assetId}"]`)';
  assert.ok(workflow.indexOf(reselect) > workflow.indexOf("await verifyPackagedUnusedAssetDeletion("),
    "after asserting deletion cleared selection, explicitly select the preserved attachment for the next linked-document action");
  assert.doesNotMatch(workflow, /delete_desktop_asset_original/);
});
