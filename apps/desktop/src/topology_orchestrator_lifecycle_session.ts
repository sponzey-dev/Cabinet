import { createGraphTimelineTickScheduler, type GraphTimelineTimerPort } from "./graph_timeline_tick_scheduler.ts";
import type {
  TopologyLifecycleProbeSession,
  TopologyLifecycleResourceSnapshot,
  TopologyLifecycleSnapshot,
} from "./topology_lifecycle_probe.ts";
import type {
  TopologyLayoutAdapter,
  TopologyLayoutRequest,
  TopologyLayoutResult,
  TopologyRendererAdapter,
  TopologyRendererCamera,
  TopologyRendererEvent,
  TopologyRendererModel,
  TopologyRendererViewport,
} from "./topology_renderer_port.ts";
import { TopologyVisualOrchestrator } from "./topology_visual_orchestrator.ts";

export function createTopologyOrchestratorLifecycleSession<Host>(options: {
  readonly host: Host;
  readonly model: TopologyRendererModel;
  readonly renderer: TopologyRendererAdapter<Host>;
  readonly layout: TopologyLayoutAdapter;
  readonly timer: GraphTimelineTimerPort;
  readonly initialCamera?: TopologyRendererCamera;
  readonly isStageVisible?: () => boolean;
}): TopologyLifecycleProbeSession {
  const renderer = new TrackedRenderer(options.renderer, options.isStageVisible);
  const layout = new TrackedLayout(options.layout);
  const timeline = createTrackedTimelineScheduler(options.timer);
  const orchestrator = new TopologyVisualOrchestrator(renderer, layout, {
    onNodeSelected() {},
    onNodeActivated() {},
    onFailure() {},
  });
  let mounted = false;
  let disposed = false;

  return Object.freeze({
    async mount() {
      if (disposed) throw new Error("TOPOLOGY_LIFECYCLE_SESSION_DISPOSED");
      await orchestrator.mount(options.host, options.model, true, options.initialCamera);
      mounted = true;
      timeline.scheduler.request(() => undefined, 320);
      await Promise.resolve();
    },
    snapshot(): TopologyLifecycleSnapshot {
      if (!mounted || disposed) throw new Error("TOPOLOGY_LIFECYCLE_SESSION_NOT_MOUNTED");
      return renderer.snapshot();
    },
    resize(viewport: TopologyRendererViewport) {
      orchestrator.resize(viewport);
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      timeline.scheduler.dispose();
      orchestrator.dispose();
      mounted = false;
    },
    resourceSnapshot(): TopologyLifecycleResourceSnapshot {
      return Object.freeze({
        pendingTimerCount: timeline.pendingCount(),
        activeLayoutCount: layout.activeCount(),
        activeRendererCount: renderer.activeCount(),
      });
    },
  });
}

class TrackedRenderer<Host> implements TopologyRendererAdapter<Host> {
  private readonly delegate: TopologyRendererAdapter<Host>;
  private readonly stageObserver?: () => boolean;
  private model?: TopologyRendererModel;
  private camera: TopologyRendererCamera = Object.freeze({ x: 0.5, y: 0.5, ratio: 1 });
  private mounted = false;
  private disposed = false;

  constructor(delegate: TopologyRendererAdapter<Host>, stageObserver?: () => boolean) {
    this.delegate = delegate;
    this.stageObserver = stageObserver;
  }

  async mount(host: Host, model: TopologyRendererModel): Promise<void> {
    await this.delegate.mount(host, model);
    this.model = model;
    this.mounted = true;
  }
  update(model: TopologyRendererModel): void {
    this.delegate.update(model);
    this.model = model;
  }
  resize(viewport: TopologyRendererViewport): void { this.delegate.resize(viewport); }
  focusNode(key: string): void { this.delegate.focusNode(key); }
  fit(): void { this.delegate.fit(); }
  setCamera(camera: TopologyRendererCamera): void {
    this.delegate.setCamera(camera);
    this.camera = Object.freeze({ ...camera });
  }
  subscribe(listener: (event: TopologyRendererEvent) => void): () => void {
    return this.delegate.subscribe((event) => {
      if (event.type === "CameraChanged") this.camera = Object.freeze({ ...event.camera });
      listener(event);
    });
  }
  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.mounted = false;
    this.delegate.dispose();
  }
  activeCount(): number { return this.mounted && !this.disposed ? 1 : 0; }
  snapshot(): TopologyLifecycleSnapshot {
    const model = this.model;
    return Object.freeze({
      stageVisible: this.mounted
        && !this.disposed
        && Boolean(model?.nodes.length)
        && (this.stageObserver?.() ?? true),
      positionFingerprint: fingerprintPositions(model),
      cameraFingerprint: stableHash(`${this.camera.x}:${this.camera.y}:${this.camera.ratio}`),
    });
  }
}

class TrackedLayout implements TopologyLayoutAdapter {
  private readonly delegate: TopologyLayoutAdapter;
  private disposed = false;
  constructor(delegate: TopologyLayoutAdapter) {
    this.delegate = delegate;
  }
  layout(request: TopologyLayoutRequest): Promise<TopologyLayoutResult> {
    return this.delegate.layout(request);
  }
  cancel(generation: number): void { this.delegate.cancel(generation); }
  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.delegate.dispose();
  }
  activeCount(): number { return this.disposed ? 0 : 1; }
}

function createTrackedTimelineScheduler(timer: GraphTimelineTimerPort) {
  const pending = new Set<unknown>();
  const scheduler = createGraphTimelineTickScheduler({
    schedule(callback, delayMs) {
      let handle: unknown;
      let firedSynchronously = false;
      handle = timer.schedule(() => {
        firedSynchronously = true;
        pending.delete(handle);
        callback();
      }, delayMs);
      if (!firedSynchronously) pending.add(handle);
      return handle;
    },
    cancel(handle) {
      pending.delete(handle);
      timer.cancel(handle);
    },
  });
  return Object.freeze({ scheduler, pendingCount: () => pending.size });
}

function fingerprintPositions(model: TopologyRendererModel | undefined): string {
  if (!model) return stableHash("empty");
  const value = [...model.nodes]
    .sort((left, right) => left.key.localeCompare(right.key))
    .map((node) => `${node.key}:${node.position?.x ?? "u"}:${node.position?.y ?? "u"}:${node.hidden === true ? 1 : 0}`)
    .join("|");
  return stableHash(value);
}

function stableHash(value: string): string {
  let hash = 0x811c9dc5;
  for (let index = 0; index < value.length; index += 1) {
    hash ^= value.charCodeAt(index);
    hash = Math.imul(hash, 0x01000193);
  }
  return (hash >>> 0).toString(16).padStart(8, "0");
}
