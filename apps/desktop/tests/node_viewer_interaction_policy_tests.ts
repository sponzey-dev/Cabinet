import assert from "node:assert/strict";
import test from "node:test";

import {
  createIdleNodeViewerInteractionState,
  transitionNodeViewerInteraction,
} from "../src/node_viewer_interaction_policy.ts";
import { createTopologyViewerCapability } from "../src/topology_viewer_contract.ts";

const graphNode = Object.freeze({
  key: "internal-document-key",
  canNavigate: true,
  canOpenContext: true,
  canDrag: true,
});

test("pointer hover and keyboard focus request the same neighborhood emphasis", () => {
  const idle = createIdleNodeViewerInteractionState();
  const hovered = transitionNodeViewerInteraction(idle, {
    type: "PointerEntered",
    node: graphNode,
  }, createTopologyViewerCapability("global"));
  const focused = transitionNodeViewerInteraction(idle, {
    type: "FocusEntered",
    node: graphNode,
  }, createTopologyViewerCapability("global"));

  assert.deepEqual(hovered.emphasis, focused.emphasis);
  assert.deepEqual(hovered.emphasis, { type: "EmphasizeNeighborhood", key: graphNode.key });
});

test("graph click opens a navigable node while canvas click only selects it", () => {
  const graphClick = transitionNodeViewerInteraction(createIdleNodeViewerInteractionState(), {
    type: "ClickRequested",
    node: graphNode,
  }, createTopologyViewerCapability("local"));
  const canvasClick = transitionNodeViewerInteraction(createIdleNodeViewerInteractionState(), {
    type: "ClickRequested",
    node: graphNode,
  }, createTopologyViewerCapability("canvas"));
  const graphPressed = transitionNodeViewerInteraction(createIdleNodeViewerInteractionState(), {
    type: "PointerPressed",
    node: graphNode,
    point: { x: 10, y: 10 },
  }, createTopologyViewerCapability("local"));
  const graphReleased = transitionNodeViewerInteraction(graphPressed.state, {
    type: "PointerReleased",
    key: graphNode.key,
    point: { x: 12, y: 11 },
  }, createTopologyViewerCapability("local"));

  const canvasPressed = transitionNodeViewerInteraction(createIdleNodeViewerInteractionState(), {
    type: "PointerPressed",
    node: graphNode,
    point: { x: 10, y: 10 },
  }, createTopologyViewerCapability("canvas"));
  const canvasReleased = transitionNodeViewerInteraction(canvasPressed.state, {
    type: "PointerReleased",
    key: graphNode.key,
    point: { x: 12, y: 11 },
  }, createTopologyViewerCapability("canvas"));

  assert.deepEqual(graphReleased.activation, { key: graphNode.key });
  assert.deepEqual(graphClick.activation, { key: graphNode.key });
  assert.equal(graphReleased.selection, undefined);
  assert.deepEqual(canvasReleased.selection, { key: graphNode.key });
  assert.deepEqual(canvasClick.selection, { key: graphNode.key });
  assert.equal(canvasReleased.activation, undefined);
});

test("drag threshold cancels activation and completes one drag command", () => {
  const capability = createTopologyViewerCapability("global");
  const pressed = transitionNodeViewerInteraction(createIdleNodeViewerInteractionState(), {
    type: "PointerPressed",
    node: graphNode,
    point: { x: 0, y: 0 },
  }, capability);
  const dragging = transitionNodeViewerInteraction(pressed.state, {
    type: "PointerMoved",
    point: { x: 8, y: 1 },
  }, capability);
  const released = transitionNodeViewerInteraction(dragging.state, {
    type: "PointerReleased",
    key: graphNode.key,
    point: { x: 14, y: 3 },
  }, capability);

  assert.equal(dragging.state.phase, "Dragging");
  assert.deepEqual(dragging.drag, { type: "Start", key: graphNode.key, point: { x: 8, y: 1 } });
  assert.deepEqual(released.drag, { type: "Complete", key: graphNode.key, point: { x: 14, y: 3 } });
  assert.equal(released.activation, undefined);
});

test("navigation guard and explicit canvas activation fail closed", () => {
  const blockedNode = Object.freeze({ ...graphNode, canNavigate: false });
  const canvas = createTopologyViewerCapability("canvas");
  const blocked = transitionNodeViewerInteraction(createIdleNodeViewerInteractionState(), {
    type: "ActivateRequested",
    node: blockedNode,
  }, canvas);
  const allowed = transitionNodeViewerInteraction(createIdleNodeViewerInteractionState(), {
    type: "ActivateRequested",
    node: graphNode,
  }, canvas);

  assert.equal(blocked.activation, undefined);
  assert.deepEqual(allowed.activation, { key: graphNode.key });
  assert.equal("announcement" in allowed, false);
});

test("context and background events expose only commands and clear transient state", () => {
  const capability = createTopologyViewerCapability("summary");
  const opened = transitionNodeViewerInteraction(createIdleNodeViewerInteractionState(), {
    type: "ContextRequested",
    node: graphNode,
    point: { x: 20, y: 30 },
  }, capability);
  const cleared = transitionNodeViewerInteraction(opened.state, {
    type: "BackgroundActivated",
  }, capability);

  assert.deepEqual(opened.contextMenu, { type: "Open", key: graphNode.key, point: { x: 20, y: 30 } });
  assert.deepEqual(cleared.contextMenu, { type: "Close" });
  assert.equal(cleared.state.phase, "Idle");
});
