import type { TopologyRendererViewport } from "./topology_renderer_port.ts";

export interface TopologyLifecycleSnapshot {
  readonly stageVisible: boolean;
  readonly positionFingerprint: string;
  readonly cameraFingerprint: string;
}

export interface TopologyLifecycleResourceSnapshot {
  readonly pendingTimerCount: number;
  readonly activeLayoutCount: number;
  readonly activeRendererCount: number;
}

export interface TopologyLifecycleProbeSession {
  mount(): Promise<void>;
  snapshot(): TopologyLifecycleSnapshot;
  resize(viewport: TopologyRendererViewport): void;
  dispose(): void;
  resourceSnapshot(): TopologyLifecycleResourceSnapshot;
}

export interface TopologyLifecycleEvidence {
  readonly nodeCount: number;
  readonly routeCycleCount: number;
  readonly resizeSampleCount: number;
  readonly blankStageCount: number;
  readonly positionDriftCountAfterResize: number;
  readonly cameraDriftCountAfterResize: number;
  readonly pendingTimerCountAfterDispose: number;
  readonly activeLayoutCountAfterDispose: number;
  readonly activeRendererCountAfterDispose: number;
}

export interface TopologyLifecycleProbeOptions {
  readonly nodeCounts: readonly number[];
  readonly routeCycleCount: number;
  readonly viewports: readonly TopologyRendererViewport[];
  createSession(nodeCount: number, cycle: number): TopologyLifecycleProbeSession;
}

export async function collectTopologyLifecycleEvidence(
  options: TopologyLifecycleProbeOptions,
): Promise<readonly TopologyLifecycleEvidence[]> {
  validateOptions(options);
  const evidence: TopologyLifecycleEvidence[] = [];
  for (const nodeCount of options.nodeCounts) {
    const aggregate = mutableEvidence(nodeCount, options.routeCycleCount);
    for (let cycle = 0; cycle < options.routeCycleCount; cycle += 1) {
      const session = options.createSession(nodeCount, cycle);
      let failure = false;
      try {
        await session.mount();
        const baseline = validateSnapshot(session.snapshot());
        if (!baseline.stageVisible) aggregate.blankStageCount += 1;
        for (const viewport of options.viewports) {
          session.resize(viewport);
          const current = validateSnapshot(session.snapshot());
          aggregate.resizeSampleCount += 1;
          if (!current.stageVisible) aggregate.blankStageCount += 1;
          if (current.positionFingerprint !== baseline.positionFingerprint) {
            aggregate.positionDriftCountAfterResize += 1;
          }
          if (current.cameraFingerprint !== baseline.cameraFingerprint) {
            aggregate.cameraDriftCountAfterResize += 1;
          }
        }
      } catch {
        failure = true;
      }
      try {
        session.dispose();
        const resources = validateResources(session.resourceSnapshot());
        aggregate.pendingTimerCountAfterDispose += resources.pendingTimerCount;
        aggregate.activeLayoutCountAfterDispose += resources.activeLayoutCount;
        aggregate.activeRendererCountAfterDispose += resources.activeRendererCount;
      } catch {
        failure = true;
      }
      if (failure) throw new Error("TOPOLOGY_LIFECYCLE_PROBE_FAILED");
    }
    evidence.push(Object.freeze({ ...aggregate }));
  }
  return Object.freeze(evidence);
}

function validateOptions(options: TopologyLifecycleProbeOptions): void {
  if (!options.nodeCounts.length || options.nodeCounts.some((count) => !Number.isInteger(count) || count <= 0)) {
    throw new Error("TOPOLOGY_LIFECYCLE_NODE_COUNT_INVALID");
  }
  if (!Number.isInteger(options.routeCycleCount) || options.routeCycleCount <= 0) {
    throw new Error("TOPOLOGY_LIFECYCLE_ROUTE_CYCLE_INVALID");
  }
  if (!options.viewports.length || options.viewports.some((viewport) =>
    ![viewport.width, viewport.height, viewport.pixelRatio].every((value) => Number.isFinite(value) && value > 0)
  )) {
    throw new Error("TOPOLOGY_LIFECYCLE_VIEWPORT_INVALID");
  }
}

function validateSnapshot(snapshot: TopologyLifecycleSnapshot): TopologyLifecycleSnapshot {
  if (!snapshot || typeof snapshot.stageVisible !== "boolean"
    || !snapshot.positionFingerprint || !snapshot.cameraFingerprint) {
    throw new Error("TOPOLOGY_LIFECYCLE_SNAPSHOT_INVALID");
  }
  return snapshot;
}

function validateResources(snapshot: TopologyLifecycleResourceSnapshot): TopologyLifecycleResourceSnapshot {
  if (!snapshot || Object.values(snapshot).some((value) => !Number.isInteger(value) || value < 0)) {
    throw new Error("TOPOLOGY_LIFECYCLE_RESOURCE_SNAPSHOT_INVALID");
  }
  return snapshot;
}

function mutableEvidence(nodeCount: number, routeCycleCount: number): {
  -readonly [Key in keyof TopologyLifecycleEvidence]: TopologyLifecycleEvidence[Key]
} {
  return {
    nodeCount,
    routeCycleCount,
    resizeSampleCount: 0,
    blankStageCount: 0,
    positionDriftCountAfterResize: 0,
    cameraDriftCountAfterResize: 0,
    pendingTimerCountAfterDispose: 0,
    activeLayoutCountAfterDispose: 0,
    activeRendererCountAfterDispose: 0,
  };
}
