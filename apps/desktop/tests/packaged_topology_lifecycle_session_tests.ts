import assert from "node:assert/strict";
import test from "node:test";
import { Window } from "happy-dom";

import { createPackagedTopologyLifecycleSession } from "../src/packaged_topology_lifecycle_session.ts";
import { createTopologyRendererModel } from "../src/topology_visual_orchestrator.ts";
import type {
  TopologyLayoutAdapter,
  TopologyLayoutRequest,
  TopologyRendererAdapter,
  TopologyRendererEvent,
  TopologyRendererModel,
} from "../src/topology_renderer_port.ts";

const MODEL = createTopologyRendererModel(
  [{ identity: "doc-a", kind: "document", label: "문서", canNavigate: true }],
  [],
);

test("packaged topology session observes a real canvas and removes its host on dispose", async () => {
  const window = new Window();
  const renderer = new CanvasRenderer(false);
  const session = createPackagedTopologyLifecycleSession({
    document: window.document as unknown as Document,
    model: MODEL,
    timer: new FakeTimer(),
    renderer,
    layout: new ImmediateLayout(),
  });

  await session.mount();
  assert.equal(session.snapshot().stageVisible, true);
  assert.equal(window.document.body.querySelectorAll("[data-topology-scale-host]").length, 1);
  session.dispose();

  assert.equal(window.document.body.querySelectorAll("[data-topology-scale-host]").length, 0);
  assert.equal(session.resourceSnapshot().activeRendererCount, 0);
});

test("packaged topology session reports a canvas left by renderer disposal", async () => {
  const window = new Window();
  const session = createPackagedTopologyLifecycleSession({
    document: window.document as unknown as Document,
    model: MODEL,
    timer: new FakeTimer(),
    renderer: new CanvasRenderer(true),
    layout: new ImmediateLayout(),
  });
  await session.mount();
  session.dispose();
  assert.equal(session.resourceSnapshot().activeRendererCount, 1);
  assert.equal(window.document.body.querySelectorAll("[data-topology-scale-host]").length, 0);
});

test("packaged topology session marks a mounted renderer without canvas as blank", async () => {
  const window = new Window();
  const session = createPackagedTopologyLifecycleSession({
    document: window.document as unknown as Document,
    model: MODEL,
    timer: new FakeTimer(),
    renderer: new CanvasRenderer(false, false),
    layout: new ImmediateLayout(),
  });
  await session.mount();
  assert.equal(session.snapshot().stageVisible, false);
  session.dispose();
});

class CanvasRenderer implements TopologyRendererAdapter<HTMLElement> {
  private readonly leaveCanvas: boolean;
  private readonly appendCanvas: boolean;
  private host?: HTMLElement;
  private listener?: (event: TopologyRendererEvent) => void;
  constructor(leaveCanvas: boolean, appendCanvas = true) {
    this.leaveCanvas = leaveCanvas;
    this.appendCanvas = appendCanvas;
  }
  async mount(host: HTMLElement, _model: TopologyRendererModel): Promise<void> {
    this.host = host;
    if (this.appendCanvas) host.appendChild(host.ownerDocument.createElement("canvas"));
  }
  update(): void {}
  resize(): void {}
  focusNode(): void {}
  fit(): void {}
  setCamera(): void {}
  subscribe(listener: (event: TopologyRendererEvent) => void): () => void {
    this.listener = listener;
    return () => { this.listener = undefined; };
  }
  dispose(): void {
    if (!this.leaveCanvas) this.host?.querySelector("canvas")?.remove();
  }
}

class ImmediateLayout implements TopologyLayoutAdapter {
  async layout(request: TopologyLayoutRequest) {
    return { generation: request.generation, positions: new Map(request.nodes.map((node) => [node.key, { x: 0.5, y: 0.5 }])) };
  }
  cancel(): void {}
  dispose(): void {}
}

class FakeTimer {
  schedule(): unknown { return 1; }
  cancel(): void {}
}
