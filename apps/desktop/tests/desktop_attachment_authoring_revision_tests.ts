import assert from "node:assert/strict";
import test from "node:test";
import { LocalDesktopCommandClientError, type CurrentDocumentView, type SaveDocumentRevisionCommand } from "@sponzey-cabinet/client-core";
import { DocumentSaveCoordinatorState, createDocumentSaveCoordinator, transitionDocumentSaveCoordinator } from "@sponzey-cabinet/ui";
import { createDesktopDocumentAuthoringController } from "../src/desktop_document_authoring_controller.ts";

const query = { queryName: "get-current-document" as const, workspaceId: "workspace-1", documentId: "doc-1" };

test("attachment baseline: a metadata-only native commit makes an unrefreshed authoring save conflict", async () => {
  const f = fixture();
  await f.controller.open(query);
  f.attach();
  f.controller.changeContent("body one\n\n![[asset:synthetic-image|image]]");
  const saved = await f.controller.manualSave();
  assert.equal(saved.saveState, DocumentSaveCoordinatorState.SaveFailed);
  assert.equal(saved.errorCode, "DOCUMENT_AUTHORING_VERSION_CONFLICT");
  assert.equal(f.current().body, "body one");
});

test("attachment readback advances the exact save base before appending an image reference", async () => {
  const f = fixture();
  await f.controller.open(query);
  f.attach();
  const reconciled = await f.controller.synchronizeAttachmentRevision(query);
  assert.equal(reconciled.accepted, true);
  assert.equal(reconciled.snapshot.expectedVersionId, "v2");
  const body = "body one\n\n![[asset:synthetic-image|image]]";
  f.controller.changeContent(body);
  const saved = await f.controller.manualSave();
  assert.equal(saved.saveState, DocumentSaveCoordinatorState.Saved);
  assert.equal(f.calls[0].expectedVersionId, "v2");
  assert.equal(f.current().body, body);
});

test("metadata-only attachment readback preserves unsaved draft and revision until that draft is saved", async () => {
  const f = fixture();
  await f.controller.open(query);
  const draft = f.controller.changeContent("한글 draft\n\n[[Target]]");
  f.attach();
  const reconciled = await f.controller.synchronizeAttachmentRevision(query);
  assert.equal(reconciled.accepted, true);
  assert.equal(reconciled.snapshot.body, draft.body);
  assert.equal(reconciled.snapshot.revision, draft.revision);
  assert.equal(reconciled.snapshot.persistedRevision, 0);
  assert.equal(reconciled.snapshot.saveState, DocumentSaveCoordinatorState.Dirty);
  const saved = await f.controller.manualSave();
  assert.equal(saved.saveState, DocumentSaveCoordinatorState.Saved);
  assert.equal(f.current().body, draft.body);
  assert.equal(f.calls[0].expectedVersionId, "v2");
});

test("attachment readback rejects a changed canonical body without replacing a local draft", async () => {
  const f = fixture();
  await f.controller.open(query);
  f.controller.changeContent("unsaved local draft");
  f.attach("different externally saved content");
  const before = f.controller.snapshot();
  const reconciled = await f.controller.synchronizeAttachmentRevision(query);
  assert.equal(reconciled.accepted, false);
  assert.deepEqual(f.controller.snapshot(), before);
  assert.equal(f.calls.length, 0);
});

test("attachment readback storage failure preserves the current draft and reports a typed failure", async () => {
  const f = fixture();
  await f.controller.open(query);
  f.controller.changeContent("unsaved local text");
  const before = f.controller.snapshot();
  f.readNext(Promise.reject(new Error("synthetic storage unavailable")));
  const result = await f.controller.synchronizeAttachmentRevision(query);
  assert.equal(result.accepted, false);
  assert.equal(result.errorCode, "DOCUMENT_AUTHORING_STORAGE_UNAVAILABLE");
  assert.deepEqual(f.controller.snapshot(), before);
  assert.equal(f.calls.length, 0);
});

test("late attachment readback cannot replace another opened document", async () => {
  const f = fixture();
  await f.controller.open(query);
  const pending = deferred<CurrentDocumentView>();
  f.readNext(pending.promise);
  const reconciliation = f.controller.synchronizeAttachmentRevision(query);
  await f.controller.open({ ...query, documentId: "doc-2" });
  const before = f.controller.snapshot();
  pending.resolve({ ...f.current(), versionId: "attachment-v2" });
  assert.equal((await reconciliation).accepted, false);
  assert.deepEqual(f.controller.snapshot(), before);
  assert.equal(before.documentId, "doc-2");
});

test("late attachment readback cannot rewind a newer accepted current version", async () => {
  const f = fixture();
  await f.controller.open(query);
  const pending = deferred<CurrentDocumentView>();
  f.readNext(pending.promise);
  const old = f.controller.synchronizeAttachmentRevision(query);
  f.attach(); f.attach();
  assert.equal((await f.controller.synchronizeAttachmentRevision(query)).accepted, true);
  pending.resolve({ ...f.current(), versionId: "v2" });
  assert.equal((await old).accepted, false);
  assert.equal(f.controller.snapshot().expectedVersionId, "v3");
});

test("attachment readback cannot rebase an in-flight save", async () => {
  const f = fixture();
  await f.controller.open(query);
  f.controller.changeContent("saving body");
  const gate = deferred<void>(); f.saveGate(gate.promise);
  const saving = f.controller.manualSave();
  try {
    const before = f.controller.snapshot();
    assert.equal(before.saveState, DocumentSaveCoordinatorState.Saving);
    assert.equal((await f.controller.synchronizeAttachmentRevision(query)).accepted, false);
    assert.deepEqual(f.controller.snapshot(), before);
  } finally { gate.resolve(); await saving; }
});

test("attachment reconciliation uses the last successfully saved body as its base", async () => {
  const f = fixture();
  await f.controller.open(query);
  f.controller.changeContent("new persisted body"); await f.controller.manualSave();
  f.attach();
  assert.equal((await f.controller.synchronizeAttachmentRevision(query)).accepted, true);
  f.controller.changeContent("next edit"); await f.controller.manualSave();
  assert.equal(f.calls[1].expectedVersionId, "v3");
  assert.equal(f.controller.snapshot().saveState, DocumentSaveCoordinatorState.Saved);
});

test("sequential attachment commits advance the same draft base without duplicate text revisions", async () => {
  const f = fixture();
  await f.controller.open(query);
  f.controller.changeContent("latest local text");
  f.attach(); assert.equal((await f.controller.synchronizeAttachmentRevision(query)).accepted, true);
  f.attach(); assert.equal((await f.controller.synchronizeAttachmentRevision(query)).accepted, true);
  assert.equal(f.controller.snapshot().revision, 1);
  assert.equal(f.controller.snapshot().persistedRevision, 0);
  await f.controller.manualSave();
  assert.equal(f.calls[0].expectedVersionId, "v3");
  assert.equal(f.current().body, "latest local text");
});

test("a rebased failed save gets a new operation identity for its changed expected version", async () => {
  const f = fixture();
  await f.controller.open(query);
  f.attach(); f.controller.changeContent("pending image reference");
  await f.controller.manualSave();
  assert.equal(f.controller.snapshot().saveState, DocumentSaveCoordinatorState.SaveFailed);
  assert.equal((await f.controller.synchronizeAttachmentRevision(query)).accepted, true);
  assert.equal(f.controller.snapshot().saveState, DocumentSaveCoordinatorState.Dirty);
  await f.controller.autosaveElapsed(800);
  assert.equal(f.controller.snapshot().saveState, DocumentSaveCoordinatorState.Saved);
  assert.notEqual(f.calls[0].operationId, f.calls[1].operationId);
  assert.equal(f.calls[1].expectedVersionId, "v2");
});

test("a no-change attachment readback preserves a failed save and its retry identity", async () => {
  const f = fixture();
  await f.controller.open(query);
  f.controller.changeContent("pending draft");
  f.failNextSave();
  await f.controller.manualSave();
  const before = f.controller.snapshot();
  assert.equal(before.saveState, DocumentSaveCoordinatorState.SaveFailed);
  assert.equal((await f.controller.synchronizeAttachmentRevision(query)).accepted, true);
  assert.deepEqual(f.controller.snapshot(), before);
  await f.controller.retrySave();
  assert.equal(f.calls[0].operationId, f.calls[1].operationId);
  assert.equal(f.controller.snapshot().saveState, DocumentSaveCoordinatorState.Saved);
});

test("external version coordinator transition keeps unsaved revision dirty and rejects stale bases", () => {
  const opened = transitionDocumentSaveCoordinator(createDocumentSaveCoordinator(), { type: "DocumentOpened", revision: 0, versionId: "v1" }).snapshot;
  const dirty = transitionDocumentSaveCoordinator(opened, { type: "ContentChanged", revision: 1, contentRef: "draft:1" }).snapshot;
  const accepted = transitionDocumentSaveCoordinator(dirty, { type: "ExternalVersionAdvanced", expectedVersionId: "v1", versionId: "v2" });
  assert.equal(accepted.snapshot.expectedVersionId, "v2");
  assert.equal(accepted.snapshot.state, DocumentSaveCoordinatorState.Dirty);
  assert.equal(accepted.snapshot.persistedRevision, 0);
  assert.equal(accepted.snapshot.dirtyContentRef, "draft:1");
  const stale = transitionDocumentSaveCoordinator(accepted.snapshot, { type: "ExternalVersionAdvanced", expectedVersionId: "v1", versionId: "v-old" });
  assert.deepEqual(stale.snapshot, accepted.snapshot);
  assert.equal(stale.ignored, true);
});

function fixture() {
  let version = 1;
  let persisted: CurrentDocumentView = { ...query, title: "Source", body: "body one", versionId: "v1" };
  let nextRead: Promise<CurrentDocumentView> | undefined;
  let saveGate: Promise<void> | undefined;
  let failNextSave = false;
  let sequence = 0;
  const calls: SaveDocumentRevisionCommand[] = [];
  const controller = createDesktopDocumentAuthoringController({
    client: {
      async getCurrentDocument(request) {
        if (nextRead) { const pending = nextRead; nextRead = undefined; return pending; }
        return { ...persisted, workspaceId: request.workspaceId, documentId: request.documentId };
      },
      async saveDocumentRevision(command) {
        calls.push(command);
        if (saveGate) await saveGate;
        if (failNextSave) { failNextSave = false; throw new LocalDesktopCommandClientError("DOCUMENT_AUTHORING_STORAGE_UNAVAILABLE", true); }
        if (command.expectedVersionId !== persisted.versionId) throw new LocalDesktopCommandClientError("DOCUMENT_AUTHORING_VERSION_CONFLICT", false);
        persisted = { ...persisted, body: command.body, versionId: `v${++version}` };
        return { status: "saved-local", workspaceId: command.workspaceId, documentId: command.documentId, currentVersionId: persisted.versionId, versionAppended: true, revision: command.revision };
      },
    },
    operationIdSource: () => `save-${++sequence}`,
    author: "synthetic", summary: "Updated", autosaveDelayMs: 800,
  });
  return { controller, calls, current: () => persisted,
    attach(body = persisted.body) { persisted = { ...persisted, body, versionId: `v${++version}` }; },
    readNext(value: Promise<CurrentDocumentView>) { nextRead = value; },
    saveGate(value: Promise<void>) { saveGate = value; },
    failNextSave() { failNextSave = true; },
  };
}

function deferred<T>() {
  let resolve!: (value: T | PromiseLike<T>) => void;
  const promise = new Promise<T>(done => { resolve = done; });
  return { promise, resolve };
}
