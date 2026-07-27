import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import { renderToStaticMarkup } from "react-dom/server";

import {
  createDesktopDocumentAuthoringWorkbenchElement,
} from "../src/react_document_authoring_workbench.ts";
import {
  DEFAULT_DOCUMENT_EDITOR_SURFACE_KIND,
} from "../src/document_editor_surface_contract.ts";
import { DocumentSaveCoordinatorState } from "@sponzey-cabinet/ui";

function snapshot() {
  return {
    documentId: "doc-1",
    title: "첫번째 문서",
    body: "# 첫번째 문서\n\n본문",
    revision: 1,
    persistedRevision: 1,
    saveState: DocumentSaveCoordinatorState.Clean,
  };
}

function callbacks() {
  return {
    onHome() {},
    onBodyChange() {},
    onSave() {},
    onRetry() {},
    onDiscard() {},
    onCancel() {},
  };
}

test("desktop editor surface contract is a runtime-independent presentation boundary", async () => {
  const source = await readFile(new URL("../src/document_editor_surface_contract.ts", import.meta.url), "utf8");

  assert.doesNotMatch(source, /from ["']react["']|from ["']react-dom/);
  assert.doesNotMatch(source, /@codemirror\/|@milkdown\/|prosemirror-/);
  assert.doesNotMatch(source, /\bHTMLElement\b|\bEditorView\b|document\.createElement/);
  assert.equal(DEFAULT_DOCUMENT_EDITOR_SURFACE_KIND, "milkdown");
});

test("desktop workbench renders the current Milkdown surface through the default surface contract", () => {
  const markup = renderToStaticMarkup(
    createDesktopDocumentAuthoringWorkbenchElement(snapshot(), callbacks()),
  );

  assert.match(markup, new RegExp(`data-editor-surface="${DEFAULT_DOCUMENT_EDITOR_SURFACE_KIND}"`));
  assert.match(markup, /aria-label="문서 편집"/);
  assert.match(markup, /data-milkdown-host="runtime-mount"/);
  assert.doesNotMatch(markup, /data-editor-surface="wysiwyg"/);
  assert.doesNotMatch(markup, /data-wysiwyg-block/);
  assert.doesNotMatch(markup, /data-codemirror-host="pending"/);
});

test("plain text source surface is not mounted from the default document workbench", () => {
  const closedMarkup = renderToStaticMarkup(
    createDesktopDocumentAuthoringWorkbenchElement(snapshot(), callbacks()),
  );

  assert.doesNotMatch(closedMarkup, /data-source-surface="plain-text-markdown"/);
  assert.doesNotMatch(closedMarkup, /aria-label="Markdown 원문"/);
  assert.doesNotMatch(closedMarkup, /data-codemirror-host="pending"/);
  assert.doesNotMatch(closedMarkup, /open-plain-text-editor/);
});

test("common editor package remains free of desktop editor runtime imports", async () => {
  const source = await readFile(new URL("../../../packages/editor/src/index.ts", import.meta.url), "utf8");

  assert.doesNotMatch(source, /@milkdown\/|prosemirror-/);
  assert.doesNotMatch(source, /react|react-dom|@codemirror\/state|@codemirror\/view/);
  assert.doesNotMatch(source, /document\.createElement|\bHTMLElement\b|\bEditorView\b/);
});

test("desktop workbench does not use hidden runtime editor provider switches", async () => {
  const source = await readFile(new URL("../src/react_document_authoring_workbench.ts", import.meta.url), "utf8");

  assert.doesNotMatch(source, /process\.env\.EDITOR|localStorage\.setItem\(["']editor-runtime/);
  assert.doesNotMatch(source, /window\.__setEditorProvider|getRuntimeConfig\(["']EDITOR/);
});
