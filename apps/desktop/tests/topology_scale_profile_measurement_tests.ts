import assert from "node:assert/strict";
import test from "node:test";

import { measureTopologyScaleProfile } from "../src/topology_scale_profile_measurement.ts";
import { validateTopologyScaleReport } from "../src/topology_scale_budget.ts";

test("scale profile measurement derives all timings and heap deltas from injected ports", async () => {
  let now = 0;
  let heapBytes = 1_000;
  let disposeCount = 0;
  const operation = (duration: number) => async () => {
    now += duration;
    heapBytes += 10;
  };
  const profile = await measureTopologyScaleProfile({
    nodeCount: 1_000,
    edgeCount: 2_000,
    sampleCount: 30,
    clock: { nowMs: () => now },
    heap: { usedBytes: async () => heapBytes },
    operations: {
      mapping: operation(1),
      query: operation(2),
      initialLayout: operation(3),
      hover: operation(4),
      pan: operation(5),
      settings: operation(6),
      resize: operation(7),
      browserReady: operation(8),
      editorInput: operation(9),
      async dispose() {
        disposeCount += 1;
        heapBytes = 1_000;
      },
    },
    observations: {
      rendererCanvasCount: () => 1,
      browserErrorCount: () => 0,
      unhandledRejectionCount: () => 0,
    },
    lifecycle: lifecycleEvidence(),
  });

  assert.deepEqual(profile, {
    nodeCount: 1_000,
    edgeCount: 2_000,
    sampleCount: 30,
    mappingP50Ms: 1,
    mappingP95Ms: 1,
    mappingMaxMs: 1,
    browserReadyMs: 8,
    editorInputDelayMs: 9,
    rendererCanvasCount: 1,
    browserErrorCount: 0,
    unhandledRejectionCount: 0,
    ...lifecycleEvidence(),
    queryP95Ms: 2,
    initialLayoutP95Ms: 3,
    hoverP95Ms: 4,
    panP95Ms: 5,
    settingsP95Ms: 6,
    resizeMaxTaskMs: 7,
    heapSampleCount: 272,
    peakHeapDeltaBytes: 2_700,
    retainedHeapDeltaBytesAfterDispose: 0,
  });
  assert.equal(disposeCount, 1);
  const sourceFingerprint = "a".repeat(64);
  assert.deepEqual(validateTopologyScaleReport({
    marker: "topology_scale_budget=passed",
    sourceFingerprint,
    appFingerprint: "b".repeat(64),
    runtime: "packaged_macos_webview",
    collectionMode: "measured",
    diagnostics: "sanitized",
    profiles: [profile],
  }, sourceFingerprint).findingIds, ["profile_5000", "profile_10000"]);
});

test("scale profile measurement disposes operations and fails closed on sampling error", async () => {
  let disposeCount = 0;
  const noOp = async () => undefined;
  await assert.rejects(() => measureTopologyScaleProfile({
    nodeCount: 1_000,
    edgeCount: 2_000,
    sampleCount: 30,
    clock: { nowMs: () => 0 },
    heap: { usedBytes: () => 0 },
    operations: {
      mapping: noOp,
      async query() { throw new Error("private failure"); },
      initialLayout: noOp,
      hover: noOp,
      pan: noOp,
      settings: noOp,
      resize: noOp,
      browserReady: noOp,
      editorInput: noOp,
      async dispose() { disposeCount += 1; },
    },
    observations: {
      rendererCanvasCount: () => 1,
      browserErrorCount: () => 0,
      unhandledRejectionCount: () => 0,
    },
    lifecycle: lifecycleEvidence(),
  }), /TOPOLOGY_SCALE_MEASUREMENT_QUERY_FAILED/);
  assert.equal(disposeCount, 1);
});

test("rejected async heap reads are normalized and still dispose operations", async () => {
  let heapReadCount = 0;
  let disposeCount = 0;
  const noOp = async () => undefined;
  await assert.rejects(() => measureTopologyScaleProfile({
    nodeCount: 1_000,
    edgeCount: 2_000,
    sampleCount: 30,
    clock: { nowMs: () => 0 },
    heap: {
      async usedBytes() {
        heapReadCount += 1;
        if (heapReadCount > 1) throw new Error("native details");
        return 1_000;
      },
    },
    operations: {
      mapping: noOp,
      query: noOp,
      initialLayout: noOp,
      hover: noOp,
      pan: noOp,
      settings: noOp,
      resize: noOp,
      browserReady: noOp,
      editorInput: noOp,
      async dispose() { disposeCount += 1; },
    },
    observations: {
      rendererCanvasCount: () => 1,
      browserErrorCount: () => 0,
      unhandledRejectionCount: () => 0,
    },
    lifecycle: lifecycleEvidence(),
  }), /TOPOLOGY_SCALE_MEASUREMENT_MAPPING_FAILED/);
  assert.equal(disposeCount, 1);
});

test("stable renderer failures survive measurement sanitization", async () => {
  let disposeCount = 0;
  const noOp = async () => undefined;
  await assert.rejects(() => measureTopologyScaleProfile({
    nodeCount: 1_000,
    edgeCount: 2_000,
    sampleCount: 30,
    clock: { nowMs: () => 0 },
    heap: { usedBytes: () => 1_000 },
    operations: {
      mapping: noOp,
      query: noOp,
      initialLayout: noOp,
      async hover() { throw new Error("TOPOLOGY_RENDERER_TRANSIENT_REFRESH_FAILED"); },
      pan: noOp,
      settings: noOp,
      resize: noOp,
      browserReady: noOp,
      editorInput: noOp,
      async dispose() { disposeCount += 1; },
    },
    observations: {
      rendererCanvasCount: () => 1,
      browserErrorCount: () => 0,
      unhandledRejectionCount: () => 0,
    },
    lifecycle: lifecycleEvidence(),
  }), /TOPOLOGY_RENDERER_TRANSIENT_REFRESH_FAILED/);
  assert.equal(disposeCount, 1);
});

function lifecycleEvidence() {
  return {
    routeCycleCount: 20,
    resizeSampleCount: 20,
    blankStageCount: 0,
    positionDriftCountAfterResize: 0,
    cameraDriftCountAfterResize: 0,
    pendingTimerCountAfterDispose: 0,
    activeLayoutCountAfterDispose: 0,
    activeRendererCountAfterDispose: 0,
  };
}
