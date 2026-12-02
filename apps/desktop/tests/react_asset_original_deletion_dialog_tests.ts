import assert from "node:assert/strict";
import test from "node:test";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Window } from "happy-dom";
import { renderToStaticMarkup } from "react-dom/server";
import { ReactAssetOriginalDeletionDialog } from "../src/react_asset_original_deletion_dialog.ts";
import { createDesktopAssetSnapshot } from "../src/desktop_asset_controller.ts";
import { requestOriginalDeletionPreview, loadOriginalDeletionPreview, mergeOriginalDeletionResult, confirmOriginalDeletion, executeOriginalDeletion } from "../src/desktop_asset_original_deletion_controller.ts";
import { OriginalAssetDeletionTransportError } from "../src/tauri_asset_original_deletion_transport.ts";
import { readFile } from "node:fs/promises";

async function ready() {
  const loading = requestOriginalDeletionPreview({ ...createDesktopAssetSnapshot("workspace-1"), state: "Ready", scope: "Workspace", selectedAssetId: "hidden-asset-id" });
  const result = await loadOriginalDeletionPreview({ async preview() { return { fileName: "자료.png", expectedAssetVersion: 1,
    canDelete: true, documentReferences: 0, canvasReferences: 0 }; }, async deleteOriginal() { return { replayed: false }; } }, loading);
  return mergeOriginalDeletionResult(loading, result);
}
test("original deletion confirmation names the file and explains retained history without private IDs", async () => {
  const snapshot = await ready();
  const html = renderToStaticMarkup(React.createElement(ReactAssetOriginalDeletionDialog, { snapshot, onConfirm() {}, onCancel() {} }));
  assert.match(html, /role="dialog"/); assert.match(html, /aria-modal="true"/);
  assert.match(html, /자료.png/); assert.match(html, /기존 백업/); assert.match(html, /과거 문서/);
  assert.match(html, /data-action="confirm-original-asset-delete"/);
  assert.doesNotMatch(html, /hidden-asset-id|operationId|snapshotRef|workspace-1/);
});
test("applying disables destructive reentry and announces progress", async () => {
  const snapshot = confirmOriginalDeletion(await ready(), () => "private-delete-op");
  const html = renderToStaticMarkup(React.createElement(ReactAssetOriginalDeletionDialog, { snapshot, onConfirm() {}, onCancel() {} }));
  assert.match(html, /삭제 중/); assert.match(html, /aria-live="polite"/);
  assert.match(html, /data-action="confirm-original-asset-delete"[^>]*disabled/);
  assert.doesNotMatch(html, /private-delete-op/);
});
test("confirmation disappears when workspace, document, scope or deletion generation changes", async () => {
  const snapshot = await ready();
  for (const changed of [
    { ...snapshot, workspaceId: "workspace-2" },
    { ...snapshot, documentId: "document-2" },
    { ...snapshot, scope: "Document" as const },
    { ...snapshot, deletionGeneration: snapshot.deletionGeneration! + 1 },
  ]) {
    const html = renderToStaticMarkup(React.createElement(ReactAssetOriginalDeletionDialog, {
      snapshot: changed, onConfirm() {}, onCancel() {},
    }));
    assert.equal(html, "", "a stale confirmation must not describe the new context");
  }
});
test("existing Assets surface and root bind separate original-delete callbacks", async () => {
  const surface = await readFile(new URL("../src/react_exploration_surfaces.ts", import.meta.url), "utf8");
  const root = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");
  assert.match(surface, /data-action.*delete-original-asset/);
  assert.match(root, /createTauriAssetOriginalDeletionTransport\(bootstrapInvoke\)/);
  assert.match(root, /onOriginalDeleteRequest:/);
  assert.match(root, /onOriginalDeleteConfirm:/);
  assert.match(root, /mergeOriginalDeletionResult/);
  assert.ok(root.includes('if (merged.originalDeletion?.phase === "Completed") {'),
    "refresh only follows verified completion, not pending or failed command");
});
test("root deletion completion refresh retains the current workspace library scope", async () => {
  const source = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");
  const handler = source.slice(source.indexOf("const runOriginalDeleteConfirm"), source.indexOf("const runAssetLink"));
  assert.match(handler, /merged\.scope === "Workspace"/);
  assert.match(handler, /await runAssetWorkspaceLibrary\(\)/);
});

test("dialog focuses cancel, traps Tab and Escape restores the existing trigger", async () => {
  const window = new Window();
  const restore = installGlobals(window);
  const container = window.document.createElement("div");
  const trigger = window.document.createElement("button");
  window.document.body.append(trigger, container);
  trigger.focus();
  const root = createRoot(container);
  let cancelled = 0;
  const snapshot = await ready();
  try {
    await act(async () => root.render(React.createElement(ReactAssetOriginalDeletionDialog, {
      snapshot, onConfirm() {}, onCancel() {
        cancelled++;
        root.render(React.createElement(ReactAssetOriginalDeletionDialog, { snapshot: { ...snapshot, originalDeletion: undefined } }));
      },
    })));
    const cancel = container.querySelector<HTMLButtonElement>("[data-action='cancel-original-asset-delete']")!;
    const confirm = container.querySelector<HTMLButtonElement>("[data-action='confirm-original-asset-delete']")!;
    assert.equal(window.document.activeElement, cancel);
    confirm.focus();
    await act(async () => confirm.dispatchEvent(new window.KeyboardEvent("keydown", { key: "Tab", bubbles: true })));
    assert.equal(window.document.activeElement, cancel);
    await act(async () => cancel.dispatchEvent(new window.KeyboardEvent("keydown", { key: "Tab", shiftKey: true, bubbles: true })));
    assert.equal(window.document.activeElement, confirm);
    await act(async () => confirm.dispatchEvent(new window.KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
    assert.equal(cancelled, 1);
    assert.equal(window.document.activeElement, trigger);
  } finally { await act(async () => root.unmount()); restore(); window.happyDOM.abort(); }
});

test("completed dialog restores focus to asset search when the deleted trigger disappeared", async () => {
  const window = new Window(); const restore = installGlobals(window);
  const container = window.document.createElement("div");
  const trigger = window.document.createElement("button");
  const search = window.document.createElement("input"); search.dataset.action = "search-assets";
  window.document.body.append(trigger, search, container); trigger.focus();
  const root = createRoot(container); const snapshot = await ready();
  try {
    await act(async () => root.render(React.createElement(ReactAssetOriginalDeletionDialog, { snapshot, onConfirm() {}, onCancel() {} })));
    trigger.remove();
    await act(async () => root.render(React.createElement(ReactAssetOriginalDeletionDialog, { snapshot: {
      ...snapshot, originalDeletion: { ...snapshot.originalDeletion!, phase: "Completed" }, selectedAssetId: undefined,
    } })));
    assert.equal(window.document.activeElement, search);
  } finally { await act(async () => root.unmount()); restore(); window.happyDOM.abort(); }
});

test("actual confirm click preserves pending selection and recovery retry uses the same request", async () => {
  const window = new Window(); const restore = installGlobals(window);
  const container = window.document.createElement("div"); window.document.body.append(container);
  const root = createRoot(container);
  let snapshot = await ready();
  const commands: unknown[] = [];
  let finish!: (value: { replayed: boolean }) => void;
  let reject!: (error: unknown) => void;
  let operationCount = 0;
  let pending: Promise<void> | undefined;
  const client = { async preview() { throw new Error("not used"); }, async deleteOriginal(request: unknown) {
    commands.push(request); return await new Promise<{ replayed: boolean }>((resolve, fail) => { finish = resolve; reject = fail; });
  } };
  const render = () => root.render(React.createElement(ReactAssetOriginalDeletionDialog, {
    snapshot, onCancel() {}, onConfirm() {
      const applying = confirmOriginalDeletion(snapshot, () => `private-op-${++operationCount}`);
      if (applying === snapshot) return;
      snapshot = applying; render();
      pending = executeOriginalDeletion(client, applying).then(result => {
        snapshot = mergeOriginalDeletionResult(snapshot, result); render();
      });
    },
  }));
  try {
    await act(async () => render());
    assert.equal(commands.length, 0);
    await act(async () => container.querySelector<HTMLButtonElement>("[data-action='confirm-original-asset-delete']")!.click());
    assert.equal(commands.length, 1); assert.equal(snapshot.selectedAssetId, "hidden-asset-id");
    assert.equal(container.querySelector<HTMLButtonElement>("[data-action='confirm-original-asset-delete']")!.disabled, true);
    await act(async () => {
      reject(new OriginalAssetDeletionTransportError("asset_original_delete.recovery_required", "RecoveryRequired", true));
      await pending;
    });
    assert.equal(snapshot.selectedAssetId, "hidden-asset-id");
    assert.match(container.textContent!, /같은 요청으로 다시 시도/);
    await act(async () => container.querySelector<HTMLButtonElement>("[data-action='confirm-original-asset-delete']")!.click());
    assert.equal(operationCount, 1); assert.deepEqual(commands[1], commands[0]);
    await act(async () => { finish({ replayed: true }); await pending; });
    assert.equal(snapshot.selectedAssetId, undefined);
    assert.equal(container.querySelector("[role='dialog']"), null);
  } finally { await act(async () => root.unmount()); restore(); window.happyDOM.abort(); }
});

function installGlobals(window: Window): () => void {
  const entries = { window, document: window.document, navigator: window.navigator,
    HTMLElement: window.HTMLElement, Element: window.Element, Node: window.Node, IS_REACT_ACT_ENVIRONMENT: true };
  const previous = new Map<string, PropertyDescriptor | undefined>();
  for (const [key, value] of Object.entries(entries)) {
    previous.set(key, Object.getOwnPropertyDescriptor(globalThis, key));
    Object.defineProperty(globalThis, key, { configurable: true, writable: true, value });
  }
  return () => { for (const [key, descriptor] of previous) {
    if (descriptor) Object.defineProperty(globalThis, key, descriptor); else Reflect.deleteProperty(globalThis, key);
  } };
}
