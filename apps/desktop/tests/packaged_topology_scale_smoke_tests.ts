import assert from "node:assert/strict";
import test from "node:test";
import {
  runPackagedTopologyScaleSmoke,
  type PackagedTopologyScaleIdentity,
} from "../src/packaged_topology_scale_smoke.ts";
import type { TopologyScaleReport } from "../src/topology_scale_budget.ts";

const SOURCE = "a".repeat(64);
const APP = "b".repeat(64);

test("packaged scale smoke validates current identity and submits a passing summary", async () => {
  const calls: Array<{ command: string; payload?: unknown }> = [];
  const passed = await runPackagedTopologyScaleSmoke({
    invoke: async (command, payload) => {
      calls.push({ command, payload });
      if (command === "get_packaged_topology_scale_identity") return identity();
      return undefined;
    },
    collect: async () => validReport(),
  });

  assert.equal(passed, true);
  assert.deepEqual(calls, [
    { command: "get_packaged_topology_scale_identity", payload: undefined },
    {
      command: "complete_packaged_topology_scale_smoke",
      payload: {
        report: {
          marker: "topology_scale_budget=passed",
          sourceFingerprint: SOURCE,
          appFingerprint: APP,
          profileCount: 3,
          findingIds: [],
          metricRows: validReport().profiles.map((profile) => Object.values(profile).join(",")),
        },
      },
    },
  ]);
});

test("packaged scale smoke submits stale and collection failures as fail-closed findings", async () => {
  const reports: unknown[] = [];
  const invoke = async (command: string, payload?: unknown) => {
    if (command === "get_packaged_topology_scale_identity") return identity();
    reports.push(payload);
    return undefined;
  };
  const stale = validReport({ sourceFingerprint: "c".repeat(64) });
  assert.equal(await runPackagedTopologyScaleSmoke({ invoke, collect: async () => stale }), false);
  assert.equal(await runPackagedTopologyScaleSmoke({
    invoke,
    collect: async () => {
      throw new Error("sensitive details must not escape");
    },
  }), false);
  assert.equal(await runPackagedTopologyScaleSmoke({
    invoke,
    collect: async () => {
      throw new Error("TOPOLOGY_SCALE_MEASUREMENT_HOVER_FAILED");
    },
  }), false);

  assert.deepEqual(reports, [
    {
      report: {
        marker: "topology_scale_budget=failed",
        sourceFingerprint: SOURCE,
        appFingerprint: APP,
        profileCount: 3,
        findingIds: ["stale_source_fingerprint"],
      },
    },
    {
      report: {
        marker: "topology_scale_budget=failed",
        sourceFingerprint: SOURCE,
        appFingerprint: APP,
        profileCount: 0,
        findingIds: ["collection_failed"],
      },
    },
    {
      report: {
        marker: "topology_scale_budget=failed",
        sourceFingerprint: SOURCE,
        appFingerprint: APP,
        profileCount: 0,
        findingIds: ["collection_topology_scale_measurement_hover_failed"],
      },
    },
  ]);
});

function identity(): PackagedTopologyScaleIdentity {
  return { enabled: true, sourceFingerprint: SOURCE, appFingerprint: APP };
}

function validReport(
  overrides: Partial<TopologyScaleReport> = {},
): TopologyScaleReport {
  const profile = (nodeCount: number) => ({
    nodeCount,
    edgeCount: nodeCount * 2,
    sampleCount: 30,
    mappingP50Ms: 1,
    mappingP95Ms: 2,
    mappingMaxMs: 3,
    browserReadyMs: 10,
    editorInputDelayMs: 1,
    rendererCanvasCount: 1,
    browserErrorCount: 0,
    unhandledRejectionCount: 0,
    routeCycleCount: 20,
    resizeSampleCount: 20,
    blankStageCount: 0,
    positionDriftCountAfterResize: 0,
    cameraDriftCountAfterResize: 0,
    pendingTimerCountAfterDispose: 0,
    activeLayoutCountAfterDispose: 0,
    activeRendererCountAfterDispose: 0,
    queryP95Ms: 2,
    initialLayoutP95Ms: 20,
    hoverP95Ms: 1,
    panP95Ms: 1,
    settingsP95Ms: 1,
    resizeMaxTaskMs: 2,
    heapSampleCount: 20,
    peakHeapDeltaBytes: 1024,
    retainedHeapDeltaBytesAfterDispose: 512,
  });
  return {
    marker: "topology_scale_budget=passed",
    sourceFingerprint: SOURCE,
    appFingerprint: APP,
    runtime: "packaged_macos_webview",
    collectionMode: "measured",
    diagnostics: "sanitized",
    profiles: [profile(1_000), profile(5_000), profile(10_000)],
    ...overrides,
  };
}
