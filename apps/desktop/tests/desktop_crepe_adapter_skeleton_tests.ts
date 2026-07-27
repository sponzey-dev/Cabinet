import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import {
  createCrepeDocumentSurfaceAdapter,
  SUPPORTED_CREPE_FORMATTING_COMMANDS,
  transitionCrepeAdapterLifecycle,
} from "../src/crepe_document_surface.ts";

test("Crepe adapter lifecycle is explicit and idempotent", () => {
  assert.equal(transitionCrepeAdapterLifecycle("Idle", "MountRequested").state, "Mounting");
  assert.equal(transitionCrepeAdapterLifecycle("Mounting", "MountSucceeded").state, "Ready");
  assert.equal(transitionCrepeAdapterLifecycle("Mounting", "MountFailed").state, "Failed");
  assert.equal(transitionCrepeAdapterLifecycle("Ready", "ExternalBodyReceived").state, "Updating");
  assert.equal(transitionCrepeAdapterLifecycle("Updating", "UpdateApplied").state, "Ready");
  assert.equal(transitionCrepeAdapterLifecycle("Ready", "DestroyRequested").state, "Destroyed");
  assert.equal(transitionCrepeAdapterLifecycle("Destroyed", "MountRequested").state, "Destroyed");
  assert.equal(transitionCrepeAdapterLifecycle("Destroyed", "ExternalBodyReceived").state, "Destroyed");
});

test("Crepe adapter satisfies the document editor surface contract without becoming the default", () => {
  const changes: Array<{ body: string; revision: number }> = [];
  const adapter = createCrepeDocumentSurfaceAdapter({
    body: "# 첫번째 문서",
    revision: 7,
    readOnly: false,
    onMarkdownChange(body, revision) {
      changes.push({ body, revision });
    },
  });

  assert.equal(adapter.surfaceKind, "milkdown");
  assert.equal(adapter.editorRuntimeKind, "milkdown-crepe");
  assert.equal(adapter.lifecycleState, "Idle");
  assert.equal(adapter.currentBody, "# 첫번째 문서");
  assert.equal(adapter.currentRevision, 7);
  assert.equal(adapter.exportMarkdown(), "# 첫번째 문서");

  adapter.applyMarkdownBody("# 두번째 문서\n\n본문", 8);
  assert.equal(adapter.currentBody, "# 두번째 문서\n\n본문");
  assert.equal(adapter.currentRevision, 8);
  assert.equal(adapter.exportMarkdown(), "# 두번째 문서\n\n본문");
  assert.deepEqual(changes, []);

  adapter.focus();
  adapter.destroy();
  adapter.destroy();
  assert.equal(adapter.lifecycleState, "Destroyed");
});

test("Crepe adapter keeps Cabinet asset identities out of presented editor markdown", () => {
  const adapter = createCrepeDocumentSurfaceAdapter({
    body: "# 문서\n\n![[asset:asset-image|첨부 이미지]]",
    revision: 1,
    readOnly: false,
    onMarkdownChange() {},
    cabinetSyntax: {
      resolveDocumentLabel() {
        return { state: "Missing", label: "찾을 수 없는 문서" };
      },
      resolveAssetLabel() {
        return { state: "Resolved", label: "첨부 이미지" };
      },
      resolveAssetPreviewDataUrl() {
        return "data:image/png;base64,AA==";
      },
      actions: {
        onOpenDocument() {},
        onOpenAssetPreview() {},
        onOpenSourceEditor() {},
      },
    },
  });

  assert.equal(adapter.currentBody, "# 문서\n\n![[asset:asset-image|첨부 이미지]]");
  assert.equal(adapter.exportMarkdown(), "# 문서\n\n![[asset:asset-image|첨부 이미지]]");
});

test("Crepe asset presentation does not emit a body change when applying the same revision", () => {
  const changes: Array<{ body: string; revision: number }> = [];
  const body = "# 문서\n\n![[asset:asset-image|첨부 이미지]]";
  const adapter = createCrepeDocumentSurfaceAdapter({
    body,
    revision: 1,
    readOnly: false,
    onMarkdownChange(nextBody, revision) {
      changes.push({ body: nextBody, revision });
    },
    cabinetSyntax: {
      resolveDocumentLabel() {
        return { state: "Missing", label: "찾을 수 없는 문서" };
      },
      resolveAssetLabel() {
        return { state: "Resolved", label: "첨부 이미지" };
      },
      resolveAssetPreviewDataUrl() {
        return "data:image/png;base64,AA==";
      },
      actions: {
        onOpenDocument() {},
        onOpenAssetPreview() {},
        onOpenSourceEditor() {},
      },
    },
  });

  adapter.applyMarkdownBody(body, 1);

  assert.equal(adapter.lifecycleState, "Idle");
  assert.equal(adapter.currentBody, body);
  assert.equal(adapter.currentRevision, 1);
  assert.equal(adapter.exportMarkdown(), body);
  assert.deepEqual(changes, []);
});

test("Crepe imports stay inside desktop crepe adapter files", async () => {
  const crepeSource = await readFile(new URL("../src/crepe_document_surface.ts", import.meta.url), "utf8");
  const sessionSource = await readFile(new URL("../src/document_markdown_session.ts", import.meta.url), "utf8");
  const workbenchSource = await readFile(new URL("../src/react_document_authoring_workbench.ts", import.meta.url), "utf8");
  const editorSource = await readFile(new URL("../../../packages/editor/src/index.ts", import.meta.url), "utf8");
  const uiPackageSource = await readFile(new URL("../../../packages/ui/package.json", import.meta.url), "utf8");

  assert.match(crepeSource, /@milkdown\/crepe/);
  assert.doesNotMatch(sessionSource, /@milkdown\/crepe|prosemirror-/u);
  assert.doesNotMatch(workbenchSource, /@milkdown\/crepe/u);
  assert.doesNotMatch(editorSource, /@milkdown\/crepe|prosemirror-/u);
  assert.doesNotMatch(uiPackageSource, /@milkdown\/crepe/u);
});

test("Crepe adapter declares and dispatches the Cabinet toolbar command contract", async () => {
  assert.deepEqual(SUPPORTED_CREPE_FORMATTING_COMMANDS, [
    "heading",
    "bold",
    "italic",
    "link",
    "wikilink",
    "list",
    "checklist",
    "table",
  ]);

  const source = await readFile(new URL("../src/crepe_document_surface.ts", import.meta.url), "utf8");
  assert.match(source, /wrapInHeadingCommand/);
  assert.match(source, /toggleStrongCommand/);
  assert.match(source, /toggleEmphasisCommand/);
  assert.match(source, /wrapInBulletListCommand/);
  assert.match(source, /insertTableCommand/);
  assert.match(source, /\[CrepeFeature\.ImageBlock\]: true/u);
  assert.match(source, /hasEditorBlobImageReference\(markdown\)/u);
  assert.match(source, /options\.onInlineImageCreated\(markdown, currentRevision \+ 1\)/u);
  assert.match(source, /presentCabinetMarkdownForEditorWithRegistry/u);
  assert.match(source, /restoreCabinetMarkdownSyntaxWithRegistry/u);
  assert.match(source, /let currentAssetImageRegistry = currentPresentation\.assetImageRegistry/u);
  assert.match(source, /currentPresentation = presentation;\s*currentPresentedBody = presentedBody;\s*currentAssetImageRegistry = presentation\.assetImageRegistry;/u);
  assert.doesNotMatch(source, /#cabinet-asset/u);
  assert.match(source, /executeCrepeFormattingCommand/);
  assert.doesNotMatch(source, /executeFormattingCommand\(command\) \{\s*return \{ status: "FallbackRequired", command \};\s*\}/u);
});

test("Crepe adapter injects the optional wikilink suggestion plugin before runtime creation", async () => {
  const source = await readFile(new URL("../src/crepe_document_surface.ts", import.meta.url), "utf8");
  assert.match(source, /createCrepeWikilinkSuggestionPlugin/u);
  assert.match(source, /nextCrepe\.editor\.use\(wikilinkSuggestionPlugin\)/u);
  assert.doesNotMatch(source, /getDocumentNavigator|searchDocuments|__TAURI__|process\.env/u);
});
