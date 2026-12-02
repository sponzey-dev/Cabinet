import assert from "node:assert/strict";
import test from "node:test";

import {
  createIdleDocumentTreeDragState,
  transitionDocumentTreeDrag,
} from "../src/document_tree_drag_state.ts";

test("document tree pointer drag moves a document into a group", () => {
  const started = transitionDocumentTreeDrag(createIdleDocumentTreeDragState(), {
    type: "Start",
    documentKey: "document-1",
  });
  const dropped = transitionDocumentTreeDrag(started.state, {
    type: "DropOnGroup",
    groupId: "group-projects",
  });

  assert.equal(started.state.status, "Dragging");
  assert.deepEqual(dropped.move, { documentKey: "document-1", groupId: "group-projects" });
  assert.equal(dropped.state.status, "Idle");
});

test("document tree pointer drag moves a grouped document back to root", () => {
  const started = transitionDocumentTreeDrag(createIdleDocumentTreeDragState(), {
    type: "Start",
    documentKey: "document-2",
  });
  const dropped = transitionDocumentTreeDrag(started.state, { type: "DropOnRoot" });

  assert.deepEqual(dropped.move, { documentKey: "document-2", groupId: undefined });
  assert.equal(dropped.state.status, "Idle");
});

test("document tree pointer drag cancellation does not request a move", () => {
  const started = transitionDocumentTreeDrag(createIdleDocumentTreeDragState(), {
    type: "Start",
    documentKey: "document-3",
  });
  const cancelled = transitionDocumentTreeDrag(started.state, { type: "Cancel" });

  assert.equal(cancelled.move, undefined);
  assert.equal(cancelled.state.status, "Idle");
});
