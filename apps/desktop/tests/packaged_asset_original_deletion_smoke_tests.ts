import assert from "node:assert/strict";
import test from "node:test";
import { readFile } from "node:fs/promises";
import { Window } from "happy-dom";
import { verifyPackagedReferencedAssetDeletion, packagedAssetImportFailureDiagnostic, packagedOriginalDeletionDialogDiagnostic } from "../src/packaged_ui_smoke.ts";

const assetId = "a".repeat(64);
const blocked = { ok: true, status: "BlockedReferenced", data: { fileName: "자료.png", expectedAssetVersion: 1,
  canDelete: false, documentReferences: 1, canvasReferences: 0 }, errorCode: null, retryable: false };

test("deletion dialog diagnostic reports bounded state labels without private text", () => {
  const window = new Window();
  const document = window.document;
  try {
    assert.equal(packagedOriginalDeletionDialogDiagnostic(document), "asset-delete-dialog-missing");
    document.body.innerHTML = '<div role="dialog"><p role="status">/private/sensitive</p><button data-action="confirm-original-asset-delete">삭제</button></div>';
    assert.equal(packagedOriginalDeletionDialogDiagnostic(document), "asset-delete-dialog-enabled");
    document.querySelector("button")!.setAttribute("disabled", "");
    assert.equal(packagedOriginalDeletionDialogDiagnostic(document), "asset-delete-dialog-other");
    document.querySelector("p")!.textContent = "삭제 가능 여부를 확인하고 있습니다.";
    assert.equal(packagedOriginalDeletionDialogDiagnostic(document), "asset-delete-dialog-loading");
    document.querySelector("p")!.textContent = "다른 작업이 사용 중입니다. 잠시 후 다시 시도하세요.";
    assert.equal(packagedOriginalDeletionDialogDiagnostic(document), "asset-delete-dialog-busy");
  } finally { window.happyDOM.abort(); }
});

test("asset import smoke diagnosis distinguishes safe failure families without echoing raw values", () => {
  assert.equal(packagedAssetImportFailureDiagnostic("COMMAND_BRIDGE_FAILED"), "asset-import-bridge");
  assert.equal(packagedAssetImportFailureDiagnostic("asset_graph_reindex.repository_unavailable"), "asset-import-graph-repository-unavailable");
  assert.equal(packagedAssetImportFailureDiagnostic("asset_graph_reindex.pointer_unavailable"), "asset-import-graph-pointer-unavailable");
  assert.equal(packagedAssetImportFailureDiagnostic("ASSET_IMPORT_READBACK_MISMATCH"), "asset-import-readback");
  assert.equal(packagedAssetImportFailureDiagnostic("/private/sensitive"), "asset-import-other");
  assert.equal(packagedAssetImportFailureDiagnostic("asset_graph_reindex./private/sensitive"), "asset-import-other");
});

async function fixture(response: unknown, changeSelection = false, enabledConfirmation = false, otherDialog = false) {
  const window = new Window();
  const oldElement = Object.getOwnPropertyDescriptor(globalThis, "HTMLElement");
  const oldButton = Object.getOwnPropertyDescriptor(globalThis, "HTMLButtonElement");
  Object.defineProperty(globalThis, "HTMLElement", { configurable: true, value: window.HTMLElement });
  Object.defineProperty(globalThis, "HTMLButtonElement", { configurable: true, value: window.HTMLButtonElement });
  const document = window.document;
  document.body.innerHTML = `<div data-selected-asset-id="${assetId}" data-asset-detail-state="Ready" data-asset-reference-count="1"></div><button data-action="delete-original-asset">원본 삭제</button>`;
  if (otherDialog) document.body.insertAdjacentHTML("afterbegin", '<div role="dialog"><p role="status">다른 확인창</p></div>');
  const actions: string[] = []; const calls: string[] = []; const progress: string[] = [];
  document.querySelector("button")!.addEventListener("click", () => {
    actions.push("preview");
    const dialog = document.createElement("div"); dialog.setAttribute("role", "dialog");
    dialog.innerHTML = `<p role="status">문서 또는 Canvas에서 사용 중인 파일은 원본을 삭제할 수 없습니다.</p><button data-action="confirm-original-asset-delete" disabled>원본 삭제</button><button data-action="cancel-original-asset-delete">취소</button>`;
    if (enabledConfirmation) dialog.querySelector("[data-action='confirm-original-asset-delete']")!.removeAttribute("disabled");
    dialog.querySelector("[data-action='cancel-original-asset-delete']")!.addEventListener("click", () => {
      actions.push("cancel"); dialog.remove();
      if (changeSelection) document.querySelector("[data-selected-asset-id]")!.setAttribute("data-selected-asset-id", "b".repeat(64));
    });
    document.body.append(dialog);
  });
  try {
    await verifyPackagedReferencedAssetDeletion(async (name, args) => {
      if (name === "report_packaged_ui_smoke_progress") {
        progress.push(args?.stage as string); return undefined;
      }
      calls.push(name); return Array.isArray(response) ? response[calls.length - 1] : response;
    }, document as unknown as Document,
      assetId, async () => {}, 20);
    return { actions, calls, progress };
  } finally {
    for (const [key, previous] of [["HTMLElement", oldElement], ["HTMLButtonElement", oldButton]] as const) {
      if (previous) Object.defineProperty(globalThis, key, previous); else Reflect.deleteProperty(globalThis, key);
    }
    window.happyDOM.abort();
  }
}

test("packaged referenced deletion uses preview only, opens a blocked confirmation and cancels", async () => {
  const result = await fixture(blocked);
  assert.deepEqual(result.actions, ["preview", "cancel"]);
  assert.deepEqual(result.calls, ["preview_desktop_asset_original_deletion", "preview_desktop_asset_original_deletion"]);
  assert.deepEqual(result.progress, ["asset-delete-preview", "asset-delete-dialog", "asset-delete-cancel", "asset-delete-readback", "asset-delete-verified"]);
});
test("eligible, malformed and selection-drift fixture cannot pass referenced deletion acceptance", async () => {
  for (const value of [{ ...blocked, status: "PreviewReady", data: { ...blocked.data, canDelete: true } }, {}, null]) {
    await assert.rejects(fixture(value));
  }
  await assert.rejects(fixture(blocked, true));
});
test("existing actual app asset workflow runs referenced deletion acceptance before unlink", async () => {
  const source = await readFile(new URL("../src/packaged_ui_smoke.ts", import.meta.url), "utf8");
  const workflow = source.slice(source.indexOf("async function runAssetActionWorkflow("), source.indexOf("async function verifyPackagedAssetInspectorGeometry("));
  assert.match(workflow, /await verifyPackagedReferencedAssetDeletion\(invoke, document, assetId, delay, timeout\)/);
  assert.ok(workflow.indexOf("verifyPackagedReferencedAssetDeletion(") < workflow.indexOf('setFailureStage("assetUnlink")'));
});

test("backend reference block cannot hide an enabled confirmation button", async () => {
  await assert.rejects(fixture(blocked, false, true), /PACKAGED_UI_MARKER_TIMEOUT/);
});
test("referenced deletion checks its own confirmation rather than another existing dialog", async () => {
  const result = await fixture(blocked, false, false, true);
  assert.deepEqual(result.actions, ["preview", "cancel"]);
});
test("cancelled confirmation cannot pass when authoritative version or references drift", async () => {
  for (const data of [{ ...blocked.data, expectedAssetVersion: 2 }, { ...blocked.data, documentReferences: 2 }]) {
    await assert.rejects(fixture([blocked, { ...blocked, data }]), /PACKAGED_UI_ASSET_DELETE_CANCEL_READBACK_CHANGED/);
  }
});
