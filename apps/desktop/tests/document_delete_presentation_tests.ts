import assert from "node:assert/strict";
import test from "node:test";

import {
  createDocumentDeletePresentationState,
  transitionDocumentDeletePresentation,
} from "../src/document_delete_presentation.ts";

const identity = {
  workspaceId: "workspace-1",
  documentId: "doc-1",
  expectedVersionId: "version-1",
  title: "삭제할 문서",
} as const;

test("document delete confirmation follows explicit request confirm and success states", () => {
  const confirming = transitionDocumentDeletePresentation(
    createDocumentDeletePresentationState(),
    { type: "Request", ...identity },
  );
  assert.equal(confirming.state.status, "Confirming");

  const deleting = transitionDocumentDeletePresentation(confirming.state, { type: "Confirm" });
  assert.equal(deleting.state.status, "Deleting");

  const completed = transitionDocumentDeletePresentation(deleting.state, {
    type: "Succeeded",
    documentId: identity.documentId,
    deletedVersionId: identity.expectedVersionId,
  });
  assert.equal(completed.state.status, "Idle");
});

test("document delete confirmation supports cancel failure and retry without losing identity", () => {
  const confirming = transitionDocumentDeletePresentation(
    createDocumentDeletePresentationState(),
    { type: "Request", ...identity },
  );
  assert.equal(
    transitionDocumentDeletePresentation(confirming.state, { type: "Cancel" }).state.status,
    "Idle",
  );
  const deleting = transitionDocumentDeletePresentation(confirming.state, { type: "Confirm" });
  const failed = transitionDocumentDeletePresentation(deleting.state, {
    type: "Failed",
    documentId: identity.documentId,
    errorCode: "DOCUMENT_REVISION_RECOVERY_REQUIRED",
    retryable: true,
  });
  assert.equal(failed.state.status, "Failed");
  assert.equal(failed.state.documentId, identity.documentId);
  assert.equal(
    transitionDocumentDeletePresentation(failed.state, { type: "Confirm" }).state.status,
    "Deleting",
  );
});

test("document delete confirmation rejects invalid and stale completion events", () => {
  const idle = createDocumentDeletePresentationState();
  const invalid = transitionDocumentDeletePresentation(idle, { type: "Confirm" });
  assert.strictEqual(invalid.state, idle);
  assert.equal(invalid.errorCode, "DOCUMENT_DELETE_INVALID_TRANSITION");

  const deleting = transitionDocumentDeletePresentation(
    transitionDocumentDeletePresentation(idle, { type: "Request", ...identity }).state,
    { type: "Confirm" },
  );
  const stale = transitionDocumentDeletePresentation(deleting.state, {
    type: "Succeeded",
    documentId: "doc-other",
    deletedVersionId: identity.expectedVersionId,
  });
  assert.equal(stale.state.status, "Deleting");
  assert.equal(stale.errorCode, "DOCUMENT_DELETE_IDENTITY_MISMATCH");
});
