import assert from "node:assert/strict";
import test from "node:test";

import { applyGraphTimelineRendererVisibility } from "../src/graph_timeline_renderer_projection.ts";
import { mapTopologyRendererModel } from "../src/sigma_topology_renderer_adapter.ts";
import type { TopologyRendererModel } from "../src/topology_renderer_port.ts";
import { createPreferredTopologyRendererModel } from "../src/topology_visual_preference.ts";
import { buildGraphTimelinePlan, createIdleGraphTimelineState, projectGraphTimelineVisibility, transitionGraphTimeline, type GraphTimelineState } from "../src/graph_timeline_controller.ts";
import { createDefaultDesktopGraphPreference } from "../src/desktop_graph_preference.ts";

const model: TopologyRendererModel = Object.freeze({
  nodes: Object.freeze([
    Object.freeze({ key: "baseline", title: "기존 문서", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "normal", position: Object.freeze({ x: 1, y: 2 }) }),
    Object.freeze({ key: "future", title: "새 문서", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "normal", position: Object.freeze({ x: 3, y: 4 }) }),
  ]),
  edges: Object.freeze([
    Object.freeze({ key: "edge", sourceKey: "baseline", targetKey: "future", kind: "document_link", emphasis: "normal" }),
  ]),
});

test("timeline renderer projection preserves topology and position while applying visibility", () => {
  const projected = applyGraphTimelineRendererVisibility(model, {
    visibleNodeKeys: ["baseline"],
    visibleEdgeKeys: [],
  });

  assert.deepEqual(projected.nodes.map((node) => node.key), ["baseline", "future"]);
  assert.deepEqual(projected.nodes.map((node) => node.hidden), [false, true]);
  assert.deepEqual(projected.nodes.map((node) => node.position), [{ x: 1, y: 2 }, { x: 3, y: 4 }]);
  assert.deepEqual(projected.edges.map((edge) => [edge.key, edge.hidden]), [["edge", true]]);
  assert.equal(model.nodes[1]?.hidden, undefined);
  assert.throws(
    () => applyGraphTimelineRendererVisibility(model, { visibleNodeKeys: ["missing"], visibleEdgeKeys: [] }),
    /GRAPH_TIMELINE_VISIBLE_NODE_UNKNOWN/,
  );
});

test("Sigma mapper forwards hidden node and edge attributes without dropping identity", () => {
  const projected = applyGraphTimelineRendererVisibility(model, {
    visibleNodeKeys: ["baseline"],
    visibleEdgeKeys: [],
  });
  const runtime = mapTopologyRendererModel(projected);

  assert.deepEqual(runtime.nodes.map((node) => [node.key, node.hidden]), [
    ["baseline", false],
    ["future", true],
  ]);
  assert.deepEqual(runtime.edges.map((edge) => [edge.key, edge.hidden]), [["edge", true]]);
});

test("timeline projection keeps enabled presentation tags attached to visible current documents", () => {
  const documents = [
    { identity: "early", label: "이전 문서", kind: "document" as const, kindLabel: "문서", breadcrumbLabel: "", state: "resolved" as const, canNavigate: true, tags: ["공유"], createdAtEpochMs: 1 },
    { identity: "later", label: "나중 문서", kind: "document" as const, kindLabel: "문서", breadcrumbLabel: "", state: "resolved" as const, canNavigate: true, tags: ["공유", "나중"], createdAtEpochMs: 2 },
  ];
  const preference = createDefaultDesktopGraphPreference();
  const rendered = createPreferredTopologyRendererModel(documents, [], undefined, undefined, { ...preference.global, includeTags: true });
  const plan = buildGraphTimelinePlan(documents);
  const edges = rendered.edges.map(edge => ({ id: edge.key, sourceId: edge.sourceKey, targetId: edge.targetKey }));
  const idle = createIdleGraphTimelineState(plan);
  const project = (state: GraphTimelineState) => applyGraphTimelineRendererVisibility(rendered, projectGraphTimelineVisibility(documents, edges, plan, state));
  const names = (projected: TopologyRendererModel) => projected.nodes.filter(node => !node.hidden).map(node => node.title).sort();

  assert.deepEqual(names(project(idle)), ["#공유", "#나중", "나중 문서", "이전 문서"].sort());
  assert.equal(project(idle).edges.filter(edge => !edge.hidden).length, 3);
  const start = transitionGraphTimeline(idle, { type: "Play" }, plan);
  assert.deepEqual(names(project(start)), []);
  const first = transitionGraphTimeline(start, { type: "Tick" }, plan);
  assert.deepEqual(names(project(first)), ["#공유", "이전 문서"].sort());
  assert.equal(project(first).edges.filter(edge => !edge.hidden).length, 1);
  assert.deepEqual(names(project(transitionGraphTimeline(first, { type: "Reset" }, plan))), names(project(idle)));
  assert.equal(plan.totalSteps, 2, "presentation tags must not create extra document timeline steps");
  assert.equal(rendered.nodes.some(node => node.hidden !== undefined), false, "projection must not mutate the original model");
});

test("timeline tag visibility does not synthesize unrelated nodes or bypass explicit endpoint guards", () => {
  const tagged: TopologyRendererModel = {
    nodes: [...model.nodes, { key: "tag", title: "#태그", kind: "tag", selected: false, center: false, canNavigate: false, emphasis: "normal" }],
    edges: [...model.edges, { key: "not-a-tag-relation", sourceKey: "baseline", targetKey: "tag", kind: "attachment_reference", emphasis: "normal" }],
  };
  const projected = applyGraphTimelineRendererVisibility(tagged, { visibleNodeKeys: ["baseline"], visibleEdgeKeys: [] });
  assert.equal(projected.nodes.find(node => node.key === "tag")?.hidden, true);
  assert.equal(projected.edges.find(edge => edge.key === "not-a-tag-relation")?.hidden, true);
  assert.throws(() => applyGraphTimelineRendererVisibility(tagged, { visibleNodeKeys: ["baseline"], visibleEdgeKeys: ["edge"] }), /GRAPH_TIMELINE_VISIBLE_EDGE_ENDPOINT_HIDDEN/u);
});
