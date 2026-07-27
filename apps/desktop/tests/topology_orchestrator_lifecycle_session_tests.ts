import assert from "node:assert/strict";
import test from "node:test";

import { createTopologyOrchestratorLifecycleSession } from "../src/topology_orchestrator_lifecycle_session.ts";
import { createTopologyRendererModel } from "../src/topology_visual_orchestrator.ts";
import type {
  TopologyLayoutAdapter,
  TopologyLayoutRequest,
  TopologyRendererAdapter,
  TopologyRendererEvent,
  TopologyRendererModel,
} from "../src/topology_renderer_port.ts";

const MODEL = createTopologyRendererModel([
  { identity: "private-doc-a", kind: "document", label: "첫 문서", canNavigate: true },
  { identity: "private-doc-b", kind: "document", label: "두번째 문서", canNavigate: true },
], [{ id: "edge-a-b", sourceId: "private-doc-a", targetId: "private-doc-b", kind: "document_link" }]);

test("orchestrator lifecycle session tracks stable resize and releases all owned resources", async () => {
  const renderer = new FakeRenderer();
  const layout = new FakeLayout();
  const timer = new FakeTimer();
  const session = createTopologyOrchestratorLifecycleSession({
    host: {},
    model: MODEL,
    renderer,
    layout,
    timer,
    initialCamera: { x: 0.4, y: 0.6, ratio: 0.8 },
  });

  await session.mount();
  assert.deepEqual(session.resourceSnapshot(), {
    pendingTimerCount: 1,
    activeLayoutCount: 1,
    activeRendererCount: 1,
  });
  const before = session.snapshot();
  session.resize({ width: 900, height: 600, pixelRatio: 2 });
  assert.deepEqual(session.snapshot(), before);
  assert.doesNotMatch(before.positionFingerprint, /private-doc/u);

  session.dispose();
  session.dispose();
  assert.deepEqual(session.resourceSnapshot(), {
    pendingTimerCount: 0,
    activeLayoutCount: 0,
    activeRendererCount: 0,
  });
  assert.equal(renderer.disposeCount, 1);
  assert.equal(layout.disposeCount, 1);
  assert.equal(timer.cancelCount, 1);
});

test("orchestrator lifecycle session rejects snapshots outside mounted lifetime", async () => {
  const session = createTopologyOrchestratorLifecycleSession({
    host: {},
    model: MODEL,
    renderer: new FakeRenderer(),
    layout: new FakeLayout(),
    timer: new FakeTimer(),
  });
  assert.throws(() => session.snapshot(), /TOPOLOGY_LIFECYCLE_SESSION_NOT_MOUNTED/);
  await session.mount();
  session.dispose();
  assert.throws(() => session.resize({ width: 1, height: 1, pixelRatio: 1 }), /TOPOLOGY_VISUAL_DISPOSED/);
});

class FakeRenderer implements TopologyRendererAdapter<object> {
  model?: TopologyRendererModel;
  disposeCount = 0;
  private listener?: (event: TopologyRendererEvent) => void;
  async mount(_host: object, model: TopologyRendererModel): Promise<void> { this.model = model; }
  update(model: TopologyRendererModel): void { this.model = model; }
  resize(): void {}
  focusNode(): void {}
  fit(): void {}
  setCamera(): void {}
  subscribe(listener: (event: TopologyRendererEvent) => void): () => void {
    this.listener = listener;
    return () => { this.listener = undefined; };
  }
  dispose(): void { this.disposeCount += 1; }
}

class FakeLayout implements TopologyLayoutAdapter {
  disposeCount = 0;
  async layout(request: TopologyLayoutRequest) {
    return {
      generation: request.generation,
      positions: new Map(request.nodes.map((node, index) => [node.key, { x: index + 1, y: index + 2 }])),
    };
  }
  cancel(): void {}
  dispose(): void { this.disposeCount += 1; }
}

class FakeTimer {
  cancelCount = 0;
  private nextHandle = 0;
  schedule(): unknown { return ++this.nextHandle; }
  cancel(): void { this.cancelCount += 1; }
}
