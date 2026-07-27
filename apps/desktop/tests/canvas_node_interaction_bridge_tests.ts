import assert from "node:assert/strict";
import test from "node:test";

import {
  decideCanvasNodeContextInteraction,
  decideCanvasNodeEmphasis,
  decideCanvasNodeInteraction,
  toCanvasNodeCapability,
} from "../src/canvas_node_interaction_bridge.ts";

test("Canvas primary interaction selects while explicit activation opens only available targets", () => {
  const document = toCanvasNodeCapability({
    nodeId: "node-1",
    targetKind: "document",
    targetStatus: "available",
  });
  const missing = toCanvasNodeCapability({
    nodeId: "node-2",
    targetKind: "attachment",
    targetStatus: "missing",
  });

  assert.deepEqual(decideCanvasNodeInteraction(document, "select").selection, { key: "node-1" });
  assert.equal(decideCanvasNodeInteraction(document, "select").activation, undefined);
  assert.deepEqual(decideCanvasNodeInteraction(document, "activate").activation, { key: "node-1" });
  assert.equal(decideCanvasNodeInteraction(missing, "activate").activation, undefined);
});

test("Canvas hover focus and context use the common interaction policy commands", () => {
  const document = toCanvasNodeCapability({
    nodeId: "node-1",
    targetKind: "document",
    targetStatus: "available",
  });

  assert.deepEqual(decideCanvasNodeEmphasis(document, true).emphasis, {
    type: "EmphasizeNeighborhood",
    key: "node-1",
  });
  assert.deepEqual(decideCanvasNodeEmphasis(document, false).emphasis, { type: "Clear" });
  assert.deepEqual(
    decideCanvasNodeContextInteraction(document, { x: 10, y: 20 }).contextMenu,
    { type: "Open", key: "node-1", point: { x: 10, y: 20 } },
  );
});

test("Canvas text cards remain selectable and draggable but are not navigable", () => {
  const note = toCanvasNodeCapability({
    nodeId: "note-1",
    targetKind: "text",
    targetStatus: "available",
  });

  assert.equal(note.canNavigate, false);
  assert.equal(note.canDrag, true);
  assert.deepEqual(decideCanvasNodeInteraction(note, "select").selection, { key: "note-1" });
});
