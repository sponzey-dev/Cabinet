import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { createRoot } from "react-dom/client";
import { flushSync } from "react-dom";
import { EditorView } from "@codemirror/view";
import { DocumentSaveCoordinatorState } from "@sponzey-cabinet/ui";
import { createDesktopDocumentAuthoringWorkbenchElement } from "../apps/desktop/src/react_document_authoring_workbench.ts";
import { createMilkdownTestDomRoot } from "../apps/desktop/tests/support/milkdown_roundtrip_support.ts";

// Isolated presentation diagnostic. Never reads, drives, or writes the running app.
const source = "조합 확인\n한글 입력 보존\n\n편집 저장 확인\n";
const fragment = await readFile(new URL("./source-apply-fragment.md", import.meta.url), "utf8");
const resultFileName = process.argv[2] ?? "task0003-source-apply-diagnostic.json";
assert.match(resultFileName, /^task0003-[a-z0-9-]+\.json$/u);
const edited = `${source}\n${fragment}`;
const { root, restore } = createMilkdownTestDomRoot();
const reactRoot = createRoot(root);
let current = source;
let revision = 0;
let applied = 0;
const saves: string[] = [];
const wait = () => new Promise(resolve => setTimeout(resolve, 150));
const click = (action: string) => {
  const button = root.querySelector<HTMLButtonElement>(`[data-action="${action}"]`);
  assert.ok(button, `missing action ${action}`);
  flushSync(() => button.click());
};
const render = () => reactRoot.render(createDesktopDocumentAuthoringWorkbenchElement({
  workspaceId: "source-diagnostic-workspace",
  documentId: "source-diagnostic-document",
  title: "조합 확인",
  body: current,
  revision,
  persistedRevision: 0,
  expectedVersionId: "source-diagnostic-version",
  saveState: revision ? DocumentSaveCoordinatorState.Dirty : DocumentSaveCoordinatorState.Saved,
}, {
  onHome() {}, onRetry() {}, onDiscard() {}, onCancel() {},
  onBodyChange(body) { current = body; revision++; applied++; render(); },
  onSave() { saves.push(current); },
}));

try {
  flushSync(render);
  await wait();
  assert.ok(root.querySelector(".ProseMirror"), "real Milkdown must mount");
  click("open-markdown-source");
  await wait();
  const content = root.querySelector<HTMLElement>(".cm-content");
  assert.ok(content);
  const view = EditorView.findFromDOM(content);
  assert.ok(view);
  flushSync(() => view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: edited } }));
  assert.equal(current, source, "draft must remain isolated");
  click("apply-markdown-source");
  await wait();
  assert.equal(current, edited, "explicit Apply must forward exact full source");
  assert.equal(applied, 1);
  assert.equal(root.querySelector(".document-source-dialog"), null);
  click("save-document");
  assert.deepEqual(saves, [edited]);
  click("edit-unsupported-markdown-source");
  await wait();
  const reopened = EditorView.findFromDOM(root.querySelector<HTMLElement>(".cm-content")!);
  assert.equal(reopened?.state.doc.toString(), edited);
  await writeFile(new URL(resultFileName, import.meta.url), JSON.stringify({
    isolatedPresentationOnly: true, realReactCodeMirrorAndMilkdown: true,
    exactExplicitApply: "PASS", applyCount: applied,
    saveButtonReceivesExactSource: "PASS", fallbackReopenPreservesSource: "PASS",
    actualMacCommandS: "NOT_ASSESSED", actualSourceApply: "NOT_ASSESSED",
    rawContentOrIdentitiesLogged: false,
  }, null, 2) + "\n", { flag: "wx", mode: 0o600 });
  console.log("isolated_source_apply=PASS save_button_payload=PASS fallback_reopen=PASS actual_mac_cmd_s=NOT_ASSESSED");
} finally {
  flushSync(() => reactRoot.unmount());
  await wait();
  restore();
}
