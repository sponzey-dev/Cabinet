import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import {
  createMilkdownDocumentSurfaceAdapter,
  transitionMilkdownAdapterLifecycle,
} from "../src/milkdown_document_surface.ts";
import {
  applyMilkdownMarkdownChange,
  applySourceMarkdownChange,
  createDocumentMarkdownSession,
  openSourceSurface,
  requestDocumentMarkdownSessionSave,
} from "../src/document_markdown_session.ts";

test("Milkdown dependency is declared only in the desktop app package", async () => {
  const desktopPackage = JSON.parse(await readFile(new URL("../package.json", import.meta.url), "utf8"));
  const rootPackage = JSON.parse(await readFile(new URL("../../../package.json", import.meta.url), "utf8"));
  const editorPackage = JSON.parse(await readFile(new URL("../../../packages/editor/package.json", import.meta.url), "utf8"));
  const uiPackage = JSON.parse(await readFile(new URL("../../../packages/ui/package.json", import.meta.url), "utf8"));

  assert.equal(desktopPackage.dependencies["@milkdown/core"], "7.21.3");
  assert.equal(desktopPackage.dependencies["@milkdown/ctx"], "7.21.3");
  assert.equal(desktopPackage.dependencies["@milkdown/prose"], "7.21.3");
  assert.equal(desktopPackage.dependencies["@milkdown/preset-commonmark"], "7.21.3");
  assert.equal(desktopPackage.dependencies["@milkdown/preset-gfm"], "7.21.3");
  assert.equal(desktopPackage.dependencies["@milkdown/plugin-listener"], "7.21.3");
  assert.equal(desktopPackage.dependencies["@milkdown/plugin-history"], "7.21.3");
  assert.equal(desktopPackage.dependencies["@milkdown/plugin-clipboard"], "7.21.3");
  assert.equal(desktopPackage.dependencies["@milkdown/utils"], "7.21.3");
  assert.equal(desktopPackage.dependencies["@milkdown/crepe"], "7.21.3");

  const rootDeps = { ...(rootPackage.dependencies ?? {}), ...(rootPackage.devDependencies ?? {}) };
  assert.equal(rootDeps["@milkdown/core"], undefined);
  assert.equal(rootDeps["@milkdown/crepe"], undefined);
  assert.equal(editorPackage.dependencies?.["@milkdown/core"], undefined);
  assert.equal(editorPackage.dependencies?.["@milkdown/crepe"], undefined);
  assert.equal(uiPackage.dependencies?.["@milkdown/core"], undefined);
  assert.equal(uiPackage.dependencies?.["@milkdown/crepe"], undefined);
});

test("Milkdown imports stay inside desktop milkdown adapter files", async () => {
  const milkdownSource = await readFile(new URL("../src/milkdown_document_surface.ts", import.meta.url), "utf8");
  const sessionSource = await readFile(new URL("../src/document_markdown_session.ts", import.meta.url), "utf8");
  const workbenchSource = await readFile(new URL("../src/react_document_authoring_workbench.ts", import.meta.url), "utf8");
  const editorSource = await readFile(new URL("../../../packages/editor/src/index.ts", import.meta.url), "utf8");

  assert.match(milkdownSource, /@milkdown\/core/);
  assert.doesNotMatch(sessionSource, /@milkdown\/|prosemirror-/);
  assert.doesNotMatch(workbenchSource, /@milkdown\/|prosemirror-/);
  assert.doesNotMatch(editorSource, /@milkdown\/|prosemirror-/);
});

test("Milkdown skeleton adapter lifecycle is explicit and idempotent", () => {
  assert.equal(transitionMilkdownAdapterLifecycle("Idle", "MountRequested").state, "Mounting");
  assert.equal(transitionMilkdownAdapterLifecycle("Mounting", "MountSucceeded").state, "Ready");
  assert.equal(transitionMilkdownAdapterLifecycle("Mounting", "MountFailed").state, "Failed");
  assert.equal(transitionMilkdownAdapterLifecycle("Ready", "ExternalBodyReceived").state, "Updating");
  assert.equal(transitionMilkdownAdapterLifecycle("Updating", "UpdateApplied").state, "Ready");
  assert.equal(transitionMilkdownAdapterLifecycle("Ready", "DestroyRequested").state, "Destroyed");
  assert.equal(transitionMilkdownAdapterLifecycle("Destroyed", "ExternalBodyReceived").state, "Destroyed");

  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "# 첫번째 문서",
    revision: 1,
    readOnly: false,
    onMarkdownChange() {},
  });

  assert.equal(adapter.surfaceKind, "milkdown");
  assert.equal(adapter.lifecycleState, "Idle");
  adapter.applyMarkdownBody("# 첫번째 문서\n\n본문", 2);
  assert.equal(adapter.lifecycleState, "Idle");
  adapter.focus();
  adapter.destroy();
  adapter.destroy();
  assert.equal(adapter.lifecycleState, "Destroyed");
});

test("DocumentMarkdownSession forwards source edits to Milkdown with revision increment", () => {
  const session = openSourceSurface(createDocumentMarkdownSession({
    body: "# 첫번째 문서",
    revision: 3,
  })).session;

  const result = applySourceMarkdownChange(session, "# 첫번째 문서\n\n수정");

  assert.equal(result.session.state, "DirtyFromSource");
  assert.equal(result.session.body, "# 첫번째 문서\n\n수정");
  assert.equal(result.session.revision, 4);
  assert.equal(result.command.kind, "ApplyToMilkdown");
  assert.equal(result.command.body, "# 첫번째 문서\n\n수정");
});

test("DocumentMarkdownSession rejects stale source overwrite after Milkdown changes", () => {
  const opened = openSourceSurface(createDocumentMarkdownSession({
    body: "# 첫번째 문서",
    revision: 10,
  })).session;

  const milkdownChanged = applyMilkdownMarkdownChange(opened, "# 첫번째 문서\n\nMilkdown 변경").session;
  const sourceResult = applySourceMarkdownChange(milkdownChanged, "# 첫번째 문서\n\n오래된 원문 변경");
  const saveResult = requestDocumentMarkdownSessionSave(sourceResult.session);

  assert.equal(milkdownChanged.state, "SourceConflict");
  assert.equal(sourceResult.session.state, "SourceConflict");
  assert.equal(sourceResult.command.kind, "BlockSave");
  assert.equal(sourceResult.errorCode, "DOCUMENT_SOURCE_REVISION_CONFLICT");
  assert.equal(saveResult.command.kind, "BlockSave");
  assert.equal(saveResult.errorCode, "DOCUMENT_SOURCE_REVISION_CONFLICT");
});

test("DocumentMarkdownSession treats same body source updates as no-op", () => {
  const opened = openSourceSurface(createDocumentMarkdownSession({
    body: "# 첫번째 문서",
    revision: 2,
  })).session;

  const result = applySourceMarkdownChange(opened, "# 첫번째 문서");

  assert.equal(result.session.state, "SourceOpenWithRevision");
  assert.equal(result.session.revision, 2);
  assert.equal(result.command.kind, "Noop");
});
