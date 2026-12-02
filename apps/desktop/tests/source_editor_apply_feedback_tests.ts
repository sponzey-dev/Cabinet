import assert from "node:assert/strict";
import test from "node:test";
import React from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { EditorView } from "@codemirror/view";
import { EditorState } from "@codemirror/state";
import { ReactDocumentSourceEditorController } from "../src/react_document_source_editor_dialog.ts";
import { requestCodeMirrorDocumentReplacement } from "../src/codemirror_document_editor.ts";
import { createMilkdownTestDomRoot } from "./support/milkdown_roundtrip_support.ts";

const settle = () => new Promise(resolve => setTimeout(resolve, 150));
const initial = "원문 확인\n\n[[대상 문서]]";
const draft = `${initial}\n\n초안 보존`;

async function openDraft(root: HTMLElement): Promise<EditorView> {
  flushSync(() => root.querySelector<HTMLButtonElement>('[data-action="open-markdown-source"]')!.click());
  await settle();
  const editor = EditorView.findFromDOM(root.querySelector<HTMLElement>(".cm-content")!)!;
  flushSync(() => editor.dispatch({ changes: { from: 0, to: editor.state.doc.length, insert: draft } }));
  return editor;
}

test("source apply immediately locks one captured draft and shows progress until completion", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const reactRoot = createRoot(root);
  let complete!: () => void;
  const outcome = new Promise<void>(resolve => { complete = resolve; });
  const received: string[] = [];
  try {
    flushSync(() => reactRoot.render(React.createElement(ReactDocumentSourceEditorController, {
      body: initial,
      onApply(body) {
        assert.equal(root.querySelector<HTMLButtonElement>('[data-action="apply-markdown-source"]')!.disabled, true);
        assert.match(root.querySelector('[role="status"]')!.textContent!, /적용/);
        received.push(body);
        return outcome;
      },
    })));
    const editor = await openDraft(root);
    const latestDraft = `${draft}\n마지막 입력`;
    editor.dispatch({ changes: { from: editor.state.doc.length, insert: "\n마지막 입력" } });
    const apply = root.querySelector<HTMLButtonElement>('[data-action="apply-markdown-source"]')!;
    apply.click();
    apply.click();
    assert.equal(apply.disabled, true);
    assert.match(apply.textContent!, /적용 중/);
    const dialog = root.querySelector<HTMLElement>('[role="dialog"]')!;
    assert.equal(dialog.getAttribute("aria-busy"), "true");
    assert.equal(editor.state.facet(EditorState.readOnly), true);
    assert.equal(editor.contentDOM.getAttribute("contenteditable"), "false");
    const cancel = root.querySelector<HTMLButtonElement>('[data-action="cancel-markdown-source"]')!;
    assert.equal(cancel.disabled, true);
    cancel.click();
    dialog.dispatchEvent(new window.KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }));
    let bubbledSave = false;
    const onSave = () => { bubbledSave = true; };
    window.addEventListener("keydown", onSave);
    const saveKey = new window.KeyboardEvent("keydown", { key: "s", metaKey: true, bubbles: true, cancelable: true });
    dialog.dispatchEvent(saveKey);
    window.removeEventListener("keydown", onSave);
    assert.equal(saveKey.defaultPrevented, true);
    assert.equal(bubbledSave, false);
    requestCodeMirrorDocumentReplacement(root.querySelector(".document-source-code-editor")!, "적용 중 새 입력");
    assert.equal(editor.state.doc.toString(), latestDraft);
    await settle();
    assert.deepEqual(received, [latestDraft]);
    assert.ok(root.querySelector('[role="dialog"]'));
    complete();
    await settle();
    assert.equal(root.querySelector('[role="dialog"]'), null);
    assert.equal(root.ownerDocument.activeElement, root.querySelector('[data-action="open-markdown-source"]'));
  } finally {
    complete();
    flushSync(() => reactRoot.unmount());
    await settle();
    restore();
  }
});

test("failed source apply preserves the draft, hides raw errors and allows one retry", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const reactRoot = createRoot(root);
  let fail!: (error: Error) => void;
  const outcome = new Promise<void>((_, reject) => { fail = reject; });
  void outcome.catch(() => {});
  let attempts = 0;
  try {
    flushSync(() => reactRoot.render(React.createElement(ReactDocumentSourceEditorController, {
      body: initial, onApply(body) { assert.equal(body, draft); return ++attempts === 1 ? outcome : undefined; },
    })));
    const editor = await openDraft(root);
    root.querySelector<HTMLButtonElement>('[data-action="apply-markdown-source"]')!.click();
    await settle();
    fail(new Error("/private/internal/source-apply-detail"));
    await settle();
    assert.ok(root.querySelector('[role="dialog"]'));
    assert.equal(editor.state.doc.toString(), draft);
    assert.equal(editor.state.facet(EditorState.readOnly), false);
    assert.doesNotMatch(root.textContent!, /private|internal|source-apply-detail/u);
    assert.match(root.querySelector('[role="alert"]')!.textContent!, /적용/);
    const retry = root.querySelector<HTMLButtonElement>('[data-action="apply-markdown-source"]')!;
    assert.equal(retry.disabled, false);
    retry.click();
    retry.click();
    await settle();
    assert.equal(attempts, 2);
    assert.equal(root.querySelector('[role="dialog"]'), null);
  } finally {
    fail(new Error("test cleanup"));
    flushSync(() => reactRoot.unmount());
    await settle();
    restore();
  }
});

test("unmount before source handoff cancels the scheduled apply", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const reactRoot = createRoot(root);
  let calls = 0;
  try {
    flushSync(() => reactRoot.render(React.createElement(ReactDocumentSourceEditorController, {
      body: initial, onApply() { calls++; },
    })));
    await openDraft(root);
    root.querySelector<HTMLButtonElement>('[data-action="apply-markdown-source"]')!.click();
    flushSync(() => reactRoot.unmount());
    await settle();
    assert.equal(calls, 0);
  } finally { restore(); }
});

test("a changed canonical body before source handoff cannot receive the stale draft", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const reactRoot = createRoot(root);
  let calls = 0;
  const onApply = () => { calls++; };
  try {
    flushSync(() => reactRoot.render(React.createElement(ReactDocumentSourceEditorController, { body: initial, onApply })));
    await openDraft(root);
    root.querySelector<HTMLButtonElement>('[data-action="apply-markdown-source"]')!.click();
    flushSync(() => reactRoot.render(React.createElement(ReactDocumentSourceEditorController, { body: "외부 변경", onApply })));
    await settle();
    assert.equal(calls, 0);
    assert.ok(root.querySelector('[role="dialog"]'));
    assert.equal(EditorView.findFromDOM(root.querySelector<HTMLElement>(".cm-content")!)!.state.doc.toString(), draft);
    assert.ok(root.querySelector('[role="alert"]'));
  } finally {
    flushSync(() => reactRoot.unmount());
    await settle();
    restore();
  }
});
