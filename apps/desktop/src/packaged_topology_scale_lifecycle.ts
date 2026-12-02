import type { GraphTimelineTimerPort } from "./graph_timeline_tick_scheduler.ts";
import {
  collectTopologyLifecycleEvidence,
  type TopologyLifecycleEvidence,
  type TopologyLifecycleProbeSession,
} from "./topology_lifecycle_probe.ts";
import { createPackagedTopologyLifecycleSession } from "./packaged_topology_lifecycle_session.ts";
import { TOPOLOGY_SCALE_NODE_COUNTS } from "./topology_scale_budget.ts";
import type { TopologyRendererModel } from "./topology_renderer_port.ts";
import { createTopologyRendererModel } from "./topology_visual_orchestrator.ts";

type ScaleNodeCount = typeof TOPOLOGY_SCALE_NODE_COUNTS[number];

const SCALE_ROUTE_CYCLE_COUNT = 20;
const SCALE_VIEWPORTS = Object.freeze([
  Object.freeze({ width: 900, height: 600, pixelRatio: 2 }),
  Object.freeze({ width: 1_280, height: 720, pixelRatio: 2 }),
]);

export function createPackagedTopologyScaleFixture(
  nodeCount: ScaleNodeCount,
): TopologyRendererModel {
  if (!TOPOLOGY_SCALE_NODE_COUNTS.includes(nodeCount)) {
    throw new Error("TOPOLOGY_SCALE_FIXTURE_NODE_COUNT_INVALID");
  }
  const nodes = Array.from({ length: nodeCount }, (_, index) => Object.freeze({
    identity: `scale-node-${index.toString().padStart(5, "0")}`,
    kind: "document" as const,
    label: `측정 문서 ${index + 1}`,
    canNavigate: true,
  }));
  const edges = Array.from({ length: nodeCount * 2 }, (_, index) => {
    const sourceIndex = index % nodeCount;
    const ring = Math.floor(index / nodeCount) + 1;
    const targetIndex = (sourceIndex + ring) % nodeCount;
    return Object.freeze({
      id: `scale-edge-${index.toString().padStart(5, "0")}`,
      sourceId: nodes[sourceIndex]!.identity,
      targetId: nodes[targetIndex]!.identity,
      kind: "document_link" as const,
    });
  });
  return createTopologyRendererModel(nodes, edges);
}

export async function collectPackagedTopologyLifecycleProfiles(options: {
  readonly document: Document;
  readonly timer: GraphTimelineTimerPort;
  readonly createSession?: (
    nodeCount: ScaleNodeCount,
    cycle: number,
    model: TopologyRendererModel,
  ) => TopologyLifecycleProbeSession;
}): Promise<readonly TopologyLifecycleEvidence[]> {
  const fixtures = new Map<ScaleNodeCount, TopologyRendererModel>();
  const fixture = (nodeCount: ScaleNodeCount) => {
    const existing = fixtures.get(nodeCount);
    if (existing) return existing;
    const created = createPackagedTopologyScaleFixture(nodeCount);
    fixtures.set(nodeCount, created);
    return created;
  };
  return collectTopologyLifecycleEvidence({
    nodeCounts: TOPOLOGY_SCALE_NODE_COUNTS,
    routeCycleCount: SCALE_ROUTE_CYCLE_COUNT,
    viewports: SCALE_VIEWPORTS,
    createSession(nodeCount, cycle) {
      const scaleNodeCount = nodeCount as ScaleNodeCount;
      const model = fixture(scaleNodeCount);
      return options.createSession?.(scaleNodeCount, cycle, model)
        ?? createPackagedTopologyLifecycleSession({
          document: options.document,
          model,
          timer: options.timer,
        });
    },
  });
}
