import type { TauriInvoke } from "./tauri_home_transport.ts";
import {
  validateTopologyScaleReport,
  type TopologyScaleReport,
} from "./topology_scale_budget.ts";

export interface PackagedTopologyScaleIdentity {
  readonly enabled: boolean;
  readonly sourceFingerprint?: string;
  readonly appFingerprint?: string;
}

export interface PackagedTopologyScaleSmokeOptions {
  readonly invoke: TauriInvoke;
  readonly collect: (
    identity: Readonly<{ sourceFingerprint: string; appFingerprint: string }>,
  ) => Promise<TopologyScaleReport>;
}

export async function runPackagedTopologyScaleSmoke(
  options: PackagedTopologyScaleSmokeOptions,
): Promise<boolean> {
  const rawIdentity = await options.invoke("get_packaged_topology_scale_identity");
  if (!isEnabledIdentity(rawIdentity)) return false;
  const identity = Object.freeze({
    sourceFingerprint: rawIdentity.sourceFingerprint,
    appFingerprint: rawIdentity.appFingerprint,
  });
  let report: TopologyScaleReport | undefined;
  let findingIds: readonly string[] = Object.freeze(["collection_failed"]);
  try {
    report = await options.collect(identity);
    findingIds = validateTopologyScaleReport(
      report,
      identity.sourceFingerprint,
      identity.appFingerprint,
    ).findingIds;
  } catch (error) {
    report = undefined;
    findingIds = Object.freeze([collectionFailureId(error)]);
  }
  const passed = findingIds.length === 0;
  try {
    await options.invoke("complete_packaged_topology_scale_smoke", {
      report: {
        marker: passed
          ? "topology_scale_budget=passed"
          : "topology_scale_budget=failed",
        sourceFingerprint: identity.sourceFingerprint,
        appFingerprint: identity.appFingerprint,
        profileCount: report?.profiles.length ?? 0,
        findingIds: [...findingIds],
        ...(passed && report ? { metricRows: report.profiles.map((p) => [
          p.nodeCount, p.edgeCount, p.sampleCount, p.mappingP50Ms, p.mappingP95Ms, p.mappingMaxMs,
          p.browserReadyMs, p.editorInputDelayMs, p.rendererCanvasCount, p.browserErrorCount,
          p.unhandledRejectionCount, p.routeCycleCount, p.resizeSampleCount, p.blankStageCount,
          p.positionDriftCountAfterResize, p.cameraDriftCountAfterResize, p.pendingTimerCountAfterDispose,
          p.activeLayoutCountAfterDispose, p.activeRendererCountAfterDispose, p.queryP95Ms,
          p.initialLayoutP95Ms, p.hoverP95Ms, p.panP95Ms, p.settingsP95Ms, p.resizeMaxTaskMs,
          p.heapSampleCount, p.peakHeapDeltaBytes, p.retainedHeapDeltaBytesAfterDispose,
        ].join(",")) } : {}),
      },
    });
  } catch {
    return false;
  }
  return passed;
}

function collectionFailureId(error: unknown): string {
  if (!(error instanceof Error)
    || !/^TOPOLOGY_(?:SCALE|RENDERER)_[A-Z0-9_]+$/.test(error.message)) {
    return "collection_failed";
  }
  return `collection_${error.message.toLowerCase()}`.slice(0, 80);
}

function isEnabledIdentity(value: unknown): value is Required<PackagedTopologyScaleIdentity> {
  if (!value || typeof value !== "object") return false;
  const candidate = value as Record<string, unknown>;
  return candidate.enabled === true
    && typeof candidate.sourceFingerprint === "string"
    && /^[a-f0-9]{64}$/.test(candidate.sourceFingerprint)
    && typeof candidate.appFingerprint === "string"
    && /^[a-f0-9]{64}$/.test(candidate.appFingerprint);
}
