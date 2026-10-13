import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { Window } from "happy-dom";
import { packagedCanvasNoteRevisionDiagnostic, packagedGraphAttachmentOpenDiagnostic } from "../src/packaged_ui_smoke.ts";
import * as smoke from "../src/packaged_ui_smoke.ts";

test("attachment open failure uses the existing opt-in progress and capture boundaries", async () => {
  const source = await readFile(new URL("../src/packaged_ui_smoke.ts", import.meta.url), "utf8");
  assert.match(source, /if \(failureStage === "documentAttachmentOpen"\) \{\s*await options.invoke\("report_packaged_ui_smoke_progress", \{\s*stage: packagedDocumentAttachmentOpenDiagnostic\(options.document, error\)/);
  assert.match(source, /"documentAttachmentTab",\s*"documentAttachmentOpen",\s*"documentHistoryTab"/);
});

test("document attachment opening reports bounded panel and action states without document data", () => {
  const window = new Window(), document = window.document;
  try {
    const diagnose = smoke.packagedDocumentAttachmentOpenDiagnostic;
    assert.equal(typeof diagnose, "function");
    assert.equal(diagnose(document), "document-attachment-panel-missing");
    for (const state of ["Idle", "Loading", "Failed"]) {
      document.body.innerHTML = `<section data-document-attachment-state="${state}"></section>`;
      assert.equal(diagnose(document), `document-attachment-${state.toLowerCase()}`);
    }
    document.body.innerHTML = '<section data-document-attachment-state="Ready"><span>sensitive document content</span></section>';
    assert.equal(diagnose(document), "document-attachment-ready-empty");
    const button = document.createElement("button");
    button.dataset.action = "select-document-asset";
    document.querySelector("section")!.append(button);
    assert.equal(diagnose(document), "document-attachment-ready-action-enabled");
    button.disabled = true;
    assert.equal(diagnose(document), "document-attachment-ready-action-disabled");
    document.querySelector("section")!.setAttribute("data-document-attachment-state", "/private/sensitive");
    assert.equal(diagnose(document), "document-attachment-state-other");
  } finally { window.happyDOM.abort(); }
});

test("attachment failure reason is bounded and does not print an arbitrary exception", () => {
  const window = new Window(), document = window.document;
  document.body.innerHTML = '<section data-document-attachment-state="Ready"><button data-action="select-document-asset"></button></section>';
  try {
    for (const [code, label] of [
      ["PACKAGED_UI_FOCUS_FAILED", "focus-failed"],
      ["PACKAGED_UI_ACTION_MISSING", "action-missing"],
      ["PACKAGED_UI_MARKER_TIMEOUT", "marker-timeout"],
      ["/private/sensitive", "other"],
    ]) {
      const result = smoke.packagedDocumentAttachmentOpenDiagnostic(document, new Error(code));
      assert.equal(result, `document-attachment-ready-action-enabled-${label}`);
      assert.ok(result.length <= 64);
      assert.match(result, /^[a-z-]+$/);
    }
  } finally { window.happyDOM.abort(); }
});

test("Canvas note revision failure diagnoses bounded surface and action states", () => {
  const window = new Window(), document = window.document;
  try {
    assert.equal(packagedCanvasNoteRevisionDiagnostic(document), "canvas-note-surface-missing");
    for (const state of ["Loading", "Mutating", "Conflict", "Failed", "Ready"]) {
      document.body.innerHTML = `<section data-exploration-surface="canvas" data-exploration-state="${state}"><button data-action="add-canvas-note"></button></section>`;
      assert.equal(packagedCanvasNoteRevisionDiagnostic(document), state === "Ready"
        ? "canvas-note-ready-action-enabled" : `canvas-note-${state.toLowerCase()}`);
    }
    document.querySelector("button")!.disabled = true;
    assert.equal(packagedCanvasNoteRevisionDiagnostic(document), "canvas-note-ready-action-disabled");
    document.querySelector("section")!.setAttribute("data-exploration-state", "/private/sensitive");
    assert.equal(packagedCanvasNoteRevisionDiagnostic(document), "canvas-note-state-other");
  } finally { window.happyDOM.abort(); }
});

test("graph attachment opening diagnoses only bounded graph and renderer states", () => {
  const window = new Window(), document = window.document;
  try {
    assert.equal(packagedGraphAttachmentOpenDiagnostic(document), "graph-attachment-open-missing");
    for (const state of ["Loading", "Failed", "Idle", "Empty", "Stale", "Repairing", "Ready"]) {
      document.body.innerHTML = `<section data-authoring-local-graph-state="${state}"><div data-topology-viewer-mode="local" data-topology-visual-state="Failed"></div></section>`;
      assert.equal(packagedGraphAttachmentOpenDiagnostic(document), state === "Ready"
        ? "graph-attachment-renderer-failed" : `graph-attachment-query-${state.toLowerCase()}`);
    }
    document.body.innerHTML = '<section data-authoring-local-graph-state="/private/sensitive"></section>';
    assert.equal(packagedGraphAttachmentOpenDiagnostic(document), "graph-attachment-open-other");
  } finally { window.happyDOM.abort(); }
});
