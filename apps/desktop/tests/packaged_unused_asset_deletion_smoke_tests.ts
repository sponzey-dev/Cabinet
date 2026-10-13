import assert from "node:assert/strict";
import test from "node:test";
import { Window } from "happy-dom";
import { verifyPackagedUnusedAssetDeletion } from "../src/packaged_ui_smoke.ts";

const unused = "a".repeat(64), preserved = "b".repeat(64);
const eligible = { ok: true, status: "PreviewReady", data: { fileName: "unused.png", expectedAssetVersion: 1,
  canDelete: true, documentReferences: 0, canvasReferences: 0 }, errorCode: null, retryable: false };
const referenced = { ...eligible, status: "BlockedReferenced", data: { ...eligible.data, canDelete: false, documentReferences: 1 } };
const absent = { ok: false, status: "NotFound", data: null, errorCode: "asset_original_delete.asset_not_found", retryable: false };

async function fixture(mode = "success") {
  const interrupted = mode.startsWith("recovery");
  const window = new Window();
  const descriptors = ["HTMLElement", "HTMLButtonElement"].map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)] as const);
  Object.defineProperty(globalThis, "HTMLElement", { configurable: true, value: window.HTMLElement });
  Object.defineProperty(globalThis, "HTMLButtonElement", { configurable: true, value: window.HTMLButtonElement });
  const document = window.document;
  document.body.innerHTML = `<main data-exploration-surface="assets" data-exploration-state="Ready" data-selected-asset-id="${unused}" data-asset-detail-state="Ready" data-asset-scope="Workspace"><button data-action="select-asset" data-asset-id="${unused}">unused</button><button data-action="select-asset" data-asset-id="${preserved}">preserved</button><button data-action="delete-original-asset">삭제</button></main>`;
  let confirmed = false;
  const actions: string[] = [], calls: string[] = [];
  document.querySelector('[data-action="delete-original-asset"]')!.addEventListener("click", () => {
    actions.push("preview");
    const dialog = document.createElement("div"); dialog.setAttribute("role", "dialog");
    dialog.innerHTML = '<button data-action="confirm-original-asset-delete">원본 삭제</button>';
    if (mode === "disabled") dialog.querySelector("button")!.setAttribute("disabled", "");
    if (mode === "early-clear") document.querySelector("main")!.setAttribute("data-selected-asset-id", "");
    dialog.querySelector("button")!.addEventListener("click", () => {
      actions.push("confirm");
      if (interrupted && mode !== "recovery-false-success" && actions.filter(action => action === "confirm").length === 1) {
        dialog.querySelector("button")!.textContent = "같은 요청으로 다시 시도";
        const cancel = document.createElement("button"); cancel.disabled = mode !== "recovery-unlocked";
        cancel.setAttribute("data-action", "cancel-original-asset-delete"); dialog.append(cancel);
        const status = document.createElement("p"); status.setAttribute("role", "status");
        status.textContent = "삭제 작업의 마무리가 필요합니다. 같은 요청으로 다시 시도하세요.";
        dialog.append(status);
        if (mode === "recovery-lost-selection") document.querySelector("main")!.setAttribute("data-selected-asset-id", "");
        return;
      }
      confirmed = true; dialog.remove();
      if (mode !== "failed-command") document.querySelector("main")!.setAttribute("data-selected-asset-id", "");
      if (mode !== "stale-list") document.querySelector(`[data-asset-id="${unused}"]`)!.remove();
      if (mode === "loading-list") document.querySelector("main")!.setAttribute("data-exploration-state", "Loading");
      if (mode === "preserved-row-loss") document.querySelector(`[data-asset-id="${preserved}"]`)!.remove();
      if (mode === "lost-scope") document.querySelector("main")!.setAttribute("data-asset-scope", "Document");
    });
    document.body.append(dialog);
  });
  try {
    await verifyPackagedUnusedAssetDeletion(async (name, args) => {
      if (name === "report_packaged_ui_smoke_progress") {
        if (interrupted && args?.stage === "unused-delete-fault-arm") actions.push("arm");
        if (interrupted && args?.stage === "unused-delete-fault-disarm") actions.push("disarm");
        return undefined;
      }
      assert.equal(name, "preview_desktop_asset_original_deletion", "the smoke must never issue the destructive IPC directly");
      const request = args?.request as { assetId: string };
      calls.push(request.assetId);
      if (request.assetId === preserved) return mode === "preserved-drift" && confirmed
        ? { ...referenced, data: { ...referenced.data, expectedAssetVersion: 2 } } : referenced;
      if (mode === "referenced") return referenced;
      if (!confirmed || mode === "retained-metadata") return eligible;
      if (mode === "unknown-absence") return { ...absent, errorCode: "COMMAND_BRIDGE_FAILED" };
      return absent;
    }, document as unknown as Document, unused, preserved, async () => {}, 20, interrupted);
    return { actions, calls };
  } finally {
    for (const [key, previous] of descriptors) {
      if (previous) Object.defineProperty(globalThis, key, previous); else Reflect.deleteProperty(globalThis, key);
    }
    window.happyDOM.abort();
  }
}

test("unused deletion confirms through UI and verifies refreshed absence plus preserved references", async () => {
  const result = await fixture();
  assert.deepEqual(result.actions, ["preview", "confirm"]);
  assert.ok(result.calls.includes(unused)); assert.equal(result.calls.filter(id => id === preserved).length, 2);
});
test("interrupted deletion preserves selection and retries through the same existing dialog", async () => {
  const result = await fixture("recovery");
  assert.deepEqual(result.actions, ["preview", "arm", "confirm", "disarm", "confirm"]);
});
test("interrupted acceptance rejects false success, lost selection and an unlocked recovery dialog", async () => {
  for (const mode of ["recovery-false-success", "recovery-lost-selection", "recovery-unlocked"]) await assert.rejects(fixture(mode));
});
test("referenced, disabled, early-clear and failed command cannot pass unused deletion", async () => {
  for (const mode of ["referenced", "disabled", "early-clear", "failed-command"]) await assert.rejects(fixture(mode));
});
test("stale list, retained metadata, unknown absence and preserved drift cannot pass", async () => {
  for (const mode of ["stale-list", "retained-metadata", "unknown-absence", "preserved-drift"]) await assert.rejects(fixture(mode));
});
test("unfinished refresh or disappearance of the preserved row cannot pass", async () => {
  for (const mode of ["loading-list", "preserved-row-loss"]) await assert.rejects(fixture(mode));
});
test("successful deletion must not silently switch the workspace library to document scope", async () => {
  await assert.rejects(fixture("lost-scope"));
});
