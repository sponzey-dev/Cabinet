import { ForceAtlas2TopologyLayoutAdapter } from "./forceatlas2_topology_layout_adapter.ts";
import { mapTopologyRendererModel, SigmaTopologyRendererAdapter } from "./sigma_topology_renderer_adapter.ts";
import type {
  TopologyLayoutAdapter,
  TopologyRendererAdapter,
  TopologyRendererCamera,
  TopologyRendererEvent,
  TopologyRendererModel,
  TopologyRendererViewport,
} from "./topology_renderer_port.ts";
import { TopologyVisualOrchestrator } from "./topology_visual_orchestrator.ts";

export async function createPackagedTopologyScaleOperationSession(options: {
  readonly document: Document;
  readonly model: TopologyRendererModel;
  readonly renderer?: TopologyRendererAdapter<HTMLElement>;
  readonly layout?: TopologyLayoutAdapter;
}) {
  const host = options.document.createElement("div");
  host.setAttribute("data-topology-scale-operation-host", "measured");
  Object.assign(host.style, {
    position: "fixed", width: "900px", height: "600px", opacity: "0.01",
    pointerEvents: "none", inset: "0 auto auto 0",
  });
  const editorProbe = options.document.createElement("textarea");
  editorProbe.setAttribute("aria-hidden", "true");
  editorProbe.style.display = "none";
  options.document.body.append(host, editorProbe);
  const renderer = new EventProbeRenderer(
    options.renderer ?? new SigmaTopologyRendererAdapter<HTMLElement>(),
  );
  const layout = options.layout ?? new ForceAtlas2TopologyLayoutAdapter();
  const orchestrator = new TopologyVisualOrchestrator(renderer, layout, {
    onNodeSelected() {}, onNodeActivated() {}, onFailure() {},
  });
  let browserErrors = 0;
  let unhandledRejections = 0;
  let disposed = false;
  let generation = 10_000;
  let alternate = false;
  let querySink = 0;
  let editorInputCount = 0;
  const view = options.document.defaultView;
  const onError = () => { browserErrors += 1; };
  const onUnhandled = () => { unhandledRejections += 1; };
  const onEditorInput = () => { editorInputCount += 1; };
  view?.addEventListener("error", onError);
  view?.addEventListener("unhandledrejection", onUnhandled);
  editorProbe.addEventListener("input", onEditorInput);
  await orchestrator.mount(host, options.model, true);
  await Promise.resolve();

  const operations = Object.freeze({
    mapping() {
      const mapped = mapTopologyRendererModel(options.model);
      if (mapped.nodes.length !== options.model.nodes.length) {
        throw new Error("TOPOLOGY_SCALE_MAPPING_INCOMPLETE");
      }
    },
    query() {
      const needle = alternate ? "측정" : "문서";
      alternate = !alternate;
      querySink = options.model.nodes.reduce(
        (count, node) => count + (node.title.includes(needle) ? 1 : 0),
        0,
      );
      if (querySink < 0) throw new Error("TOPOLOGY_SCALE_QUERY_INVALID");
    },
    async initialLayout() {
      const result = await layout.layout({
        generation: ++generation,
        nodes: options.model.nodes.map((node) => ({ key: node.key })),
        edges: options.model.edges.map((edge) => ({
          sourceKey: edge.sourceKey, targetKey: edge.targetKey,
        })),
        seed: 2_026_071_8,
        reducedMotion: true,
        iterationLimit: 80,
        timeoutMs: 800,
      });
      if (result.positions.size !== options.model.nodes.length) {
        throw new Error("TOPOLOGY_SCALE_LAYOUT_INCOMPLETE");
      }
    },
    async hover() {
      const key = options.model.nodes[0]?.key;
      if (!key) throw new Error("TOPOLOGY_SCALE_HOVER_NODE_MISSING");
      renderer.emit({ type: alternate ? "NodeHovered" : "NodeHoverCleared", key });
      alternate = !alternate;
      await Promise.resolve();
    },
    pan() {
      orchestrator.panBy(alternate ? { x: 0.001, y: -0.001 } : { x: -0.001, y: 0.001 });
      alternate = !alternate;
    },
    settings() {
      orchestrator.applyForces({
        centerStrengthPercent: alternate ? 90 : 110,
        repelStrengthPercent: 100,
        linkStrengthPercent: 100,
        linkDistancePercent: 100,
      }, false);
      alternate = !alternate;
    },
    resize() {
      orchestrator.resize(alternate
        ? { width: 900, height: 600, pixelRatio: 2 }
        : { width: 1_280, height: 720, pixelRatio: 2 });
      alternate = !alternate;
    },
    browserReady() {
      if (!host.isConnected || !host.querySelector("canvas")) {
        throw new Error("TOPOLOGY_SCALE_BROWSER_NOT_READY");
      }
    },
    editorInput() {
      const before = editorInputCount;
      const InputProbeEvent = view?.Event ?? Event;
      editorProbe.dispatchEvent(new InputProbeEvent("input"));
      if (editorInputCount !== before + 1) {
        throw new Error("TOPOLOGY_SCALE_EDITOR_INPUT_FAILED");
      }
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      view?.removeEventListener("error", onError);
      view?.removeEventListener("unhandledrejection", onUnhandled);
      editorProbe.removeEventListener("input", onEditorInput);
      orchestrator.dispose();
      editorProbe.remove();
      host.remove();
    },
  });
  return Object.freeze({
    operations,
    observations: Object.freeze({
      rendererCanvasCount: () => host.querySelectorAll("canvas").length,
      browserErrorCount: () => browserErrors,
      unhandledRejectionCount: () => unhandledRejections,
    }),
  });
}

class EventProbeRenderer implements TopologyRendererAdapter<HTMLElement> {
  private readonly delegate: TopologyRendererAdapter<HTMLElement>;
  private readonly listeners = new Set<(event: TopologyRendererEvent) => void>();
  readonly setNeighborhoodEmphasis?: (key?: string) => void;
  readonly updateNodePositions?: (
    positions: ReadonlyMap<string, Readonly<{ x: number; y: number }>>,
  ) => void;
  constructor(delegate: TopologyRendererAdapter<HTMLElement>) {
    this.delegate = delegate;
    if (delegate.setNeighborhoodEmphasis) {
      this.setNeighborhoodEmphasis = (key?: string) =>
        delegate.setNeighborhoodEmphasis?.(key);
    }
    if (delegate.updateNodePositions) {
      this.updateNodePositions = (positions) =>
        delegate.updateNodePositions?.(positions);
    }
  }
  mount(host: HTMLElement, model: TopologyRendererModel) { return this.delegate.mount(host, model); }
  update(model: TopologyRendererModel) { this.delegate.update(model); }
  resize(viewport: TopologyRendererViewport) { this.delegate.resize(viewport); }
  focusNode(key: string) { this.delegate.focusNode(key); }
  fit() { this.delegate.fit(); }
  setCamera(camera: TopologyRendererCamera) { this.delegate.setCamera(camera); }
  subscribe(listener: (event: TopologyRendererEvent) => void) {
    this.listeners.add(listener);
    const unsubscribe = this.delegate.subscribe(listener);
    return () => { this.listeners.delete(listener); unsubscribe(); };
  }
  emit(event: TopologyRendererEvent) {
    for (const listener of this.listeners) listener(Object.freeze(event));
  }
  dispose() { this.listeners.clear(); this.delegate.dispose(); }
}
