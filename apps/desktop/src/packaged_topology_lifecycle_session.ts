import { ForceAtlas2TopologyLayoutAdapter } from "./forceatlas2_topology_layout_adapter.ts";
import type { GraphTimelineTimerPort } from "./graph_timeline_tick_scheduler.ts";
import type { TopologyLifecycleProbeSession } from "./topology_lifecycle_probe.ts";
import { createTopologyOrchestratorLifecycleSession } from "./topology_orchestrator_lifecycle_session.ts";
import type {
  TopologyLayoutAdapter,
  TopologyRendererAdapter,
  TopologyRendererModel,
} from "./topology_renderer_port.ts";
import { SigmaTopologyRendererAdapter } from "./sigma_topology_renderer_adapter.ts";

export function createPackagedTopologyLifecycleSession(options: {
  readonly document: Document;
  readonly model: TopologyRendererModel;
  readonly timer: GraphTimelineTimerPort;
  readonly renderer?: TopologyRendererAdapter<HTMLElement>;
  readonly layout?: TopologyLayoutAdapter;
}): TopologyLifecycleProbeSession {
  const host = options.document.createElement("div");
  host.setAttribute("data-topology-scale-host", "measured");
  Object.assign(host.style, {
    position: "fixed",
    inset: "0 auto auto 0",
    width: "900px",
    height: "600px",
    pointerEvents: "none",
    opacity: "0.01",
    zIndex: "2147483647",
  });
  options.document.body.appendChild(host);
  const base = createTopologyOrchestratorLifecycleSession({
    host,
    model: options.model,
    renderer: options.renderer ?? new SigmaTopologyRendererAdapter<HTMLElement>(),
    layout: options.layout ?? new ForceAtlas2TopologyLayoutAdapter(),
    timer: options.timer,
    isStageVisible: () => host.isConnected && host.querySelector("canvas") !== null,
  });
  let disposed = false;
  let orphanCanvasCount = 0;

  return Object.freeze({
    mount: () => base.mount(),
    snapshot: () => base.snapshot(),
    resize: (viewport) => base.resize(viewport),
    dispose() {
      if (disposed) return;
      disposed = true;
      base.dispose();
      orphanCanvasCount = host.querySelectorAll("canvas").length;
      host.remove();
    },
    resourceSnapshot() {
      const resources = base.resourceSnapshot();
      return Object.freeze({
        ...resources,
        activeRendererCount: resources.activeRendererCount + orphanCanvasCount,
      });
    },
  });
}
