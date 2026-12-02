import type { GraphTimelineTimerPort } from "./graph_timeline_tick_scheduler.ts";
import {
  collectPackagedTopologyLifecycleProfiles,
  createPackagedTopologyScaleFixture,
} from "./packaged_topology_scale_lifecycle.ts";
import { createPackagedTopologyScaleOperationSession } from "./packaged_topology_scale_operations.ts";
import type { TauriInvoke } from "./tauri_home_transport.ts";
import {
  TOPOLOGY_SCALE_NODE_COUNTS,
  type TopologyScaleReport,
} from "./topology_scale_budget.ts";
import { measureTopologyScaleProfile } from "./topology_scale_profile_measurement.ts";
import type { TopologyLifecycleEvidence } from "./topology_lifecycle_probe.ts";
import type { TopologyRendererModel } from "./topology_renderer_port.ts";

type OperationSession = Awaited<ReturnType<typeof createPackagedTopologyScaleOperationSession>>;
type ScaleNodeCount = typeof TOPOLOGY_SCALE_NODE_COUNTS[number];

export async function collectPackagedTopologyScaleReport(options: {
  readonly identity: Readonly<{
    sourceFingerprint: string;
    appFingerprint: string;
  }>;
  readonly invoke: TauriInvoke;
  readonly document: Document;
  readonly timer: GraphTimelineTimerPort;
  readonly clock?: { nowMs(): number };
  readonly collectLifecycle?: () => Promise<readonly TopologyLifecycleEvidence[]>;
  readonly createOperationSession?: (
    model: TopologyRendererModel,
    nodeCount: ScaleNodeCount,
  ) => Promise<OperationSession>;
}): Promise<TopologyScaleReport> {
  const lifecycleProfiles = await (options.collectLifecycle?.()
    ?? collectPackagedTopologyLifecycleProfiles({
      document: options.document,
      timer: options.timer,
    }));
  const profiles = [];
  for (const nodeCount of TOPOLOGY_SCALE_NODE_COUNTS) {
    const lifecycle = lifecycleProfiles.find((profile) => profile.nodeCount === nodeCount);
    if (!lifecycle) throw new Error("TOPOLOGY_SCALE_LIFECYCLE_PROFILE_MISSING");
    const model = createPackagedTopologyScaleFixture(nodeCount);
    const session = await (options.createOperationSession?.(model, nodeCount)
      ?? createPackagedTopologyScaleOperationSession({
        document: options.document,
        model,
      }));
    profiles.push(await measureTopologyScaleProfile({
      nodeCount,
      edgeCount: model.edges.length,
      sampleCount: 30,
      clock: options.clock ?? { nowMs: () => performance.now() },
      heap: {
        usedBytes: async () => {
          const response = await options.invoke("get_packaged_topology_scale_memory");
          if (!isMemoryResponse(response)) {
            throw new Error("TOPOLOGY_SCALE_MEMORY_RESPONSE_INVALID");
          }
          return response.residentBytes;
        },
      },
      operations: session.operations,
      observations: session.observations,
      lifecycle,
    }));
  }
  return Object.freeze({
    marker: "topology_scale_budget=passed",
    sourceFingerprint: options.identity.sourceFingerprint,
    appFingerprint: options.identity.appFingerprint,
    runtime: "packaged_macos_webview",
    collectionMode: "measured",
    diagnostics: "sanitized",
    profiles: Object.freeze(profiles),
  });
}

function isMemoryResponse(value: unknown): value is { readonly residentBytes: number } {
  if (!value || typeof value !== "object") return false;
  const residentBytes = (value as Record<string, unknown>).residentBytes;
  return typeof residentBytes === "number"
    && Number.isSafeInteger(residentBytes)
    && residentBytes > 0;
}
