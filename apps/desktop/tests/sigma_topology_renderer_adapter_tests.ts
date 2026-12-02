import assert from "node:assert/strict";
import test from "node:test";

import {
  SigmaTopologyRendererAdapter,
  hasExceededSigmaDragThreshold,
  labelRenderedSizeThreshold,
  mapTopologyRendererModel,
  type SigmaTopologyRuntime,
  type SigmaTopologyRuntimeEvents,
  type SigmaTopologyRuntimeFactory,
  type SigmaTopologyRuntimeGraph,
} from "../src/sigma_topology_renderer_adapter.ts";
import type { TopologyRendererEvent, TopologyRendererModel } from "../src/topology_renderer_port.ts";

const MODEL: TopologyRendererModel = Object.freeze({
  nodes: Object.freeze([
    Object.freeze({ key: "node-a", title: "첫 문서", kind: "document", selected: true, center: true, canNavigate: true, emphasis: "primary", groupColor: "blue" }),
    Object.freeze({ key: "asset-b", title: "설계 자료", kind: "attachment", selected: false, center: false, canNavigate: false, emphasis: "neighbor", groupColor: "violet" }),
    Object.freeze({ key: "node-c", title: "무관 문서", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "muted", groupColor: "amber" }),
  ]),
  edges: Object.freeze([
    Object.freeze({ key: "edge-a-b", sourceKey: "node-a", targetKey: "asset-b", kind: "attachment_reference", emphasis: "primary" }),
  ]),
});

test("Sigma topology mapper creates safe bounded attributes and rejects invalid graph identity", () => {
  const mapped = mapTopologyRendererModel(MODEL);

  assert.equal(mapped.nodes.length, 3);
  assert.deepEqual(mapped.nodes.map((node) => node.key), ["node-a", "asset-b", "node-c"]);
  assert.deepEqual(mapped.nodes.map((node) => node.label), ["첫 문서", "설계 자료", "무관 문서"]);
  assert.ok(mapped.nodes.every((node) => Number.isFinite(node.x) && Number.isFinite(node.y)));
  assert.equal(mapped.nodes[0]?.highlighted, true);
  assert.equal(mapped.nodes[0]?.color, "#146c5d");
  assert.equal(mapped.nodes[1]?.forceLabel, true);
  assert.equal(mapped.nodes[1]?.color, "#7563a8");
  assert.equal(mapped.nodes[2]?.forceLabel, false);
  assert.equal(mapped.nodes[2]?.color, "#c8ced3");
  assert.equal(mapped.edges[0]?.zIndex, 3);
  assert.equal(mapped.edges[0]?.sourceKey, "node-a");
  assert.equal(mapped.edges[0]?.targetKey, "asset-b");
  const selected = mapTopologyRendererModel({
    nodes: [{ ...MODEL.nodes[1]!, selected: true, center: false, emphasis: "primary" }],
    edges: [],
  });
  assert.equal(selected.nodes[0]?.color, "#2b8172");
  assert.throws(
    () => mapTopologyRendererModel({ nodes: MODEL.nodes, edges: [{ ...MODEL.edges[0]!, targetKey: "missing" }] }),
    /TOPOLOGY_RENDERER_DANGLING_EDGE/,
  );
  assert.throws(
    () => mapTopologyRendererModel({ nodes: [...MODEL.nodes, MODEL.nodes[0]!], edges: [] }),
    /TOPOLOGY_RENDERER_DUPLICATE_NODE/,
  );
});

test("Sigma topology mapper applies appearance without changing graph identity", () => {
  const mapped = mapTopologyRendererModel({
    ...MODEL,
    appearance: {
      arrows: false,
      labelFadePercent: 50,
      nodeScalePercent: 150,
      linkThicknessPercent: 200,
    },
  });
  assert.equal(mapped.nodes[0]?.size, 16.5);
  assert.equal(mapped.nodes[2]?.forceLabel, false);
  assert.equal(mapped.edges[0]?.size, 4.5);
  assert.equal(mapped.edges[0]?.type, "line");
  assert.equal(mapped.labelRenderedSizeThreshold, 3);
});

test("label fade maps to a bounded zoom-aware Sigma size threshold", () => {
  assert.equal(labelRenderedSizeThreshold(0), 0);
  assert.equal(labelRenderedSizeThreshold(100), 6);
  assert.equal(labelRenderedSizeThreshold(200), 12);
  assert.equal(labelRenderedSizeThreshold(Number.NaN), 6);
  assert.equal(labelRenderedSizeThreshold(-20), 0);
  assert.equal(labelRenderedSizeThreshold(400), 12);
});

test("maximum label fade keeps center selected neighbor and pinned labels visible", () => {
  const mapped = mapTopologyRendererModel({
    nodes: [
      { key: "center", title: "중심", kind: "document", selected: false, center: true, canNavigate: true, emphasis: "primary" },
      { key: "selected", title: "선택", kind: "document", selected: true, center: false, canNavigate: true, emphasis: "primary" },
      { key: "neighbor", title: "이웃", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "neighbor" },
      { key: "pinned", title: "고정", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "normal", pinned: true },
      { key: "ordinary", title: "일반", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "normal" },
    ],
    edges: [],
    appearance: { arrows: true, labelFadePercent: 200, nodeScalePercent: 100, linkThicknessPercent: 100 },
  });

  assert.deepEqual(mapped.nodes.map((node) => node.forceLabel), [true, true, true, true, false]);
  assert.equal(mapped.labelRenderedSizeThreshold, 12);
});

test("Sigma topology mapper gives presentation tag nodes and relations distinct bounded colors", () => {
  const mapped = mapTopologyRendererModel({
    nodes: [
      { key: "doc", title: "문서", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "normal" },
      { key: "tag", title: "#cabinet", kind: "tag", selected: false, center: false, canNavigate: false, emphasis: "normal" },
    ],
    edges: [
      { key: "tag-edge", sourceKey: "doc", targetKey: "tag", kind: "tag_relation", emphasis: "normal" },
    ],
  });
  assert.equal(mapped.nodes[1]?.color, "#5f7f88");
  assert.equal(mapped.edges[0]?.color, "#8aa8ad");
});

test("Sigma drag threshold treats sub-pixel jitter as click and starts at the 6px boundary", () => {
  assert.equal(hasExceededSigmaDragThreshold({ x: 0, y: 0 }, { x: 5.9, y: 0 }), false);
  assert.equal(hasExceededSigmaDragThreshold({ x: 0, y: 0 }, { x: 6, y: 0 }), true);
  assert.equal(hasExceededSigmaDragThreshold({ x: 3, y: 4 }, { x: 9, y: 12 }), true);
});

test("Sigma topology adapter bridges mount update camera focus fit resize and events", async () => {
  const factory = new FakeRuntimeFactory();
  const adapter = new SigmaTopologyRendererAdapter<object>(factory);
  const events: TopologyRendererEvent[] = [];
  const unsubscribe = adapter.subscribe((event) => events.push(event));

  await adapter.mount({}, MODEL);
  adapter.update({ ...MODEL, nodes: MODEL.nodes.slice(0, 1), edges: [] });
  adapter.resize({ width: 900, height: 600, pixelRatio: 2 });
  adapter.focusNode("node-a");
  adapter.fit();
  adapter.setCamera({ x: 0.25, y: 0.75, ratio: 1.5 });
  adapter.setNeighborhoodEmphasis("node-a");
  adapter.setNeighborhoodEmphasis();
  adapter.updateNodePositions(new Map([["node-a", { x: 4, y: 7 }]]));
  factory.events?.nodeSelected("node-a");
  factory.events?.nodeActivated("node-a");
  factory.events?.nodeHovered("node-a");
  factory.events?.nodeHoverCleared("node-a");
  factory.events?.nodeContextRequested("node-a", { x: 12, y: 18 });
  factory.events?.backgroundActivated({ x: 21, y: 34 });
  factory.events?.nodeDragStarted("node-a", { x: 2, y: 3 });
  factory.events?.nodeDragCompleted("node-a", { x: 8, y: 9 });
  factory.events?.cameraChanged({ x: 0.5, y: 0.5, ratio: 2 });
  factory.events?.nodePositionChanged("node-a", { x: 4, y: 7 });
  unsubscribe();
  factory.events?.nodeSelected("asset-b");

  assert.equal(factory.created, 1);
  assert.deepEqual(factory.runtime.calls, [
    "update:1:0", "resize:900:600:2", "focus:node-a", "fit",
    "camera:0.25:0.75:1.5", "emphasis:node-a", "emphasis:clear", "positions:1",
  ]);
  assert.deepEqual(events, [
    { type: "NodeSelected", key: "node-a" },
    { type: "NodeActivated", key: "node-a" },
    { type: "NodeHovered", key: "node-a" },
    { type: "NodeHoverCleared", key: "node-a" },
    { type: "NodeContextRequested", key: "node-a", point: { x: 12, y: 18 } },
    { type: "BackgroundActivated", point: { x: 21, y: 34 } },
    { type: "NodeDragStarted", key: "node-a", point: { x: 2, y: 3 } },
    { type: "NodeDragCompleted", key: "node-a", point: { x: 8, y: 9 } },
    { type: "CameraChanged", camera: { x: 0.5, y: 0.5, ratio: 2 } },
    { type: "NodePositionChanged", key: "node-a", position: { x: 4, y: 7 } },
  ]);
  await assert.rejects(() => adapter.mount({}, MODEL), /TOPOLOGY_RENDERER_ALREADY_MOUNTED/);
});

test("Sigma topology adapter disposes vendor runtime and blocks post-dispose operations", async () => {
  const factory = new FakeRuntimeFactory();
  const adapter = new SigmaTopologyRendererAdapter<object>(factory);
  let eventCount = 0;
  adapter.subscribe(() => { eventCount += 1; });
  await adapter.mount({}, MODEL);

  adapter.dispose();
  adapter.dispose();
  factory.events?.nodeSelected("node-a");

  assert.equal(factory.runtime.disposeCount, 1);
  assert.equal(eventCount, 0);
  assert.throws(() => adapter.update(MODEL), /TOPOLOGY_RENDERER_NOT_MOUNTED/);
});

test("Sigma topology adapter releases a runtime that resolves after route disposal", async () => {
  let resolveRuntime: ((runtime: SigmaTopologyRuntime) => void) | undefined;
  const runtime = new FakeRuntime();
  const factory: SigmaTopologyRuntimeFactory<object> = {
    create: async () => new Promise((resolve) => { resolveRuntime = resolve; }),
  };
  const adapter = new SigmaTopologyRendererAdapter<object>(factory);
  const mounting = adapter.mount({}, MODEL);

  adapter.dispose();
  resolveRuntime?.(runtime);

  await assert.rejects(mounting, /TOPOLOGY_RENDERER_MOUNT_CANCELLED/);
  assert.equal(runtime.disposeCount, 1);
});

class FakeRuntimeFactory implements SigmaTopologyRuntimeFactory<object> {
  readonly runtime = new FakeRuntime();
  created = 0;
  events?: SigmaTopologyRuntimeEvents;

  async create(_host: object, graph: SigmaTopologyRuntimeGraph, events: SigmaTopologyRuntimeEvents): Promise<SigmaTopologyRuntime> {
    assert.equal(graph.nodes.length, 3);
    this.created += 1;
    this.events = events;
    return this.runtime;
  }
}

class FakeRuntime implements SigmaTopologyRuntime {
  readonly calls: string[] = [];
  disposeCount = 0;

  update(graph: SigmaTopologyRuntimeGraph): void { this.calls.push(`update:${graph.nodes.length}:${graph.edges.length}`); }
  resize(viewport: { readonly width: number; readonly height: number; readonly pixelRatio: number }): void { this.calls.push(`resize:${viewport.width}:${viewport.height}:${viewport.pixelRatio}`); }
  focusNode(key: string): void { this.calls.push(`focus:${key}`); }
  fit(): void { this.calls.push("fit"); }
  setCamera(camera: { readonly x: number; readonly y: number; readonly ratio: number }): void { this.calls.push(`camera:${camera.x}:${camera.y}:${camera.ratio}`); }
  setNeighborhoodEmphasis(key?: string): void { this.calls.push(`emphasis:${key ?? "clear"}`); }
  updateNodePositions(positions: ReadonlyMap<string, unknown>): void { this.calls.push(`positions:${positions.size}`); }
  dispose(): void { this.disposeCount += 1; }
}
