import assert from "node:assert/strict";
import test from "node:test";
import { Window } from "happy-dom";

import { createPackagedTopologyScaleOperationSession } from "../src/packaged_topology_scale_operations.ts";
import { createTopologyRendererModel } from "../src/topology_visual_orchestrator.ts";
import type {
  TopologyLayoutAdapter,
  TopologyLayoutRequest,
  TopologyRendererAdapter,
  TopologyRendererEvent,
  TopologyRendererModel,
} from "../src/topology_renderer_port.ts";

test("packaged scale operation session exercises renderer layout interaction and disposal", async () => {
  const window = new Window();
  const renderer = new RecordingRenderer();
  const layout = new RecordingLayout();
  const model = createTopologyRendererModel([
    { identity: "doc-a", kind: "document", label: "문서 A", canNavigate: true },
    { identity: "doc-b", kind: "document", label: "문서 B", canNavigate: true },
  ], [{ id: "edge-a", sourceId: "doc-a", targetId: "doc-b", kind: "document_link" }]);
  const session = await createPackagedTopologyScaleOperationSession({
    document: window.document as unknown as Document,
    model,
    renderer,
    layout,
  });

  await session.operations.mapping();
  await session.operations.query();
  await session.operations.initialLayout();
  await session.operations.hover();
  await session.operations.pan();
  await session.operations.settings();
  await session.operations.resize();
  await session.operations.browserReady();
  await session.operations.editorInput();

  assert.equal(renderer.mountCount, 1);
  assert.ok(renderer.updateCount >= 2);
  assert.ok(renderer.cameraCount >= 1);
  assert.ok(renderer.resizeCount >= 1);
  assert.ok(layout.layoutCount >= 3);
  assert.equal(session.observations.rendererCanvasCount(), 1);
  assert.equal(session.observations.browserErrorCount(), 0);
  assert.equal(session.observations.unhandledRejectionCount(), 0);

  await session.operations.dispose();
  assert.equal(renderer.disposeCount, 1);
  assert.equal(window.document.querySelector("[data-topology-scale-operation-host]"), null);
});

class RecordingRenderer implements TopologyRendererAdapter<HTMLElement> {
  mountCount = 0;
  updateCount = 0;
  cameraCount = 0;
  resizeCount = 0;
  disposeCount = 0;
  private listener?: (event: TopologyRendererEvent) => void;
  async mount(host: HTMLElement, _model: TopologyRendererModel): Promise<void> {
    this.mountCount += 1;
    host.append(host.ownerDocument.createElement("canvas"));
  }
  update(): void { this.updateCount += 1; }
  resize(): void { this.resizeCount += 1; }
  focusNode(): void {}
  fit(): void {}
  setCamera(): void { this.cameraCount += 1; }
  subscribe(listener: (event: TopologyRendererEvent) => void): () => void {
    this.listener = listener;
    return () => { this.listener = undefined; };
  }
  emit(event: TopologyRendererEvent): void { this.listener?.(event); }
  dispose(): void { this.disposeCount += 1; }
}

class RecordingLayout implements TopologyLayoutAdapter {
  layoutCount = 0;
  async layout(request: TopologyLayoutRequest) {
    this.layoutCount += 1;
    return {
      generation: request.generation,
      positions: new Map(request.nodes.map((node) => [node.key, { x: 0.5, y: 0.5 }])),
    };
  }
  cancel(): void {}
  dispose(): void {}
}
