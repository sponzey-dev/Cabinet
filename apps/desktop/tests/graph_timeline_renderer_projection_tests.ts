import assert from "node:assert/strict";
import test from "node:test";

import { applyGraphTimelineRendererVisibility } from "../src/graph_timeline_renderer_projection.ts";
import { mapTopologyRendererModel } from "../src/sigma_topology_renderer_adapter.ts";
import type { TopologyRendererModel } from "../src/topology_renderer_port.ts";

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
