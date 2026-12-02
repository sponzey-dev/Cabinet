import assert from "node:assert/strict";
import test from "node:test";

import {
  buildGraphTimelinePlan,
  createIdleGraphTimelineState,
  projectGraphTimelineVisibility,
  transitionGraphTimeline,
} from "../src/graph_timeline_controller.ts";
import type { GraphDisplayNode } from "../src/graph_display_presenter.ts";

function node(
  identity: string,
  createdAtEpochMs?: number,
  kind: GraphDisplayNode["kind"] = "document",
): GraphDisplayNode {
  return Object.freeze({
    identity,
    kind,
    label: `문서 ${identity}`,
    breadcrumbLabel: "",
    kindLabel: "문서",
    state: "resolved",
    canNavigate: true,
    tags: Object.freeze([]),
    ...(createdAtEpochMs === undefined ? {} : { createdAtEpochMs }),
  });
}

const nodes = Object.freeze([
  node("legacy"),
  node("later", 200),
  node("same-b", 100),
  node("same-a", 100),
  node("asset", undefined, "attachment"),
]);
const edges = Object.freeze([
  Object.freeze({ id: "legacy-edge", sourceId: "legacy", targetId: "same-a" }),
  Object.freeze({ id: "known-edge", sourceId: "same-a", targetId: "later" }),
]);

test("timeline plan uses authoritative time and identity tie-break without guessing unknown nodes", () => {
  const plan = buildGraphTimelinePlan(nodes);
  assert.deepEqual(plan.baselineNodeKeys, ["legacy", "asset"]);
  assert.deepEqual(plan.orderedNodeKeys, ["same-a", "same-b", "later"]);
  assert.equal(plan.totalSteps, 3);
  assert.throws(
    () => buildGraphTimelinePlan([node("bad", 0)]),
    /GRAPH_TIMELINE_CREATION_TIME_INVALID/,
  );
  assert.throws(
    () => buildGraphTimelinePlan([node("asset-time", 100, "attachment")]),
    /GRAPH_TIMELINE_CREATION_TIME_KIND_INVALID/,
  );
});

test("timeline state preserves cursor through pause and restores the full graph at terminal states", () => {
  const plan = buildGraphTimelinePlan(nodes);
  const idle = createIdleGraphTimelineState(plan);
  const playing = transitionGraphTimeline(idle, { type: "Play" }, plan);
  const first = transitionGraphTimeline(playing, { type: "Tick" }, plan);
  const paused = transitionGraphTimeline(first, { type: "Pause" }, plan);
  const resumed = transitionGraphTimeline(paused, { type: "Resume" }, plan);
  const second = transitionGraphTimeline(resumed, { type: "Tick" }, plan);
  const completed = transitionGraphTimeline(second, { type: "Tick" }, plan);

  assert.deepEqual(
    [idle.phase, playing.phase, first.cursor, paused.cursor, resumed.cursor, completed.phase],
    ["Idle", "Playing", 1, 1, 1, "Completed"],
  );
  assert.equal(completed.cursor, plan.totalSteps);
  assert.equal(transitionGraphTimeline(paused, { type: "Cancel" }, plan).phase, "Cancelled");
  assert.deepEqual(transitionGraphTimeline(playing, { type: "Finish" }, plan), completed);
  assert.deepEqual(transitionGraphTimeline(first, { type: "Reset" }, plan), idle);
  const disposed = transitionGraphTimeline(first, { type: "Dispose" }, plan);
  assert.equal(disposed.phase, "Disposed");
  assert.throws(
    () => transitionGraphTimeline(disposed, { type: "Play" }, plan),
    /GRAPH_TIMELINE_DISPOSED/,
  );
});

test("timeline visibility is immutable and only exposes edges with two visible endpoints", () => {
  const plan = buildGraphTimelinePlan(nodes);
  const playing = transitionGraphTimeline(createIdleGraphTimelineState(plan), { type: "Play" }, plan);
  const initial = projectGraphTimelineVisibility(nodes, edges, plan, playing);
  const first = projectGraphTimelineVisibility(
    nodes,
    edges,
    plan,
    transitionGraphTimeline(playing, { type: "Tick" }, plan),
  );
  const reset = projectGraphTimelineVisibility(
    nodes,
    edges,
    plan,
    transitionGraphTimeline(playing, { type: "Reset" }, plan),
  );

  assert.deepEqual(initial.visibleNodeKeys, ["legacy", "asset"]);
  assert.deepEqual(initial.visibleEdgeKeys, []);
  assert.deepEqual(first.visibleNodeKeys, ["legacy", "same-a", "asset"]);
  assert.deepEqual(first.visibleEdgeKeys, ["legacy-edge"]);
  assert.deepEqual(reset.visibleNodeKeys, nodes.map((item) => item.identity));
  assert.deepEqual(reset.visibleEdgeKeys, edges.map((item) => item.id));
  assert.deepEqual(nodes.map((item) => item.identity), ["legacy", "later", "same-b", "same-a", "asset"]);
});
