import assert from "node:assert/strict";
import test from "node:test";
import { Window } from "happy-dom";

import { collectPackagedTopologyScaleReport } from "../src/packaged_topology_scale_collector.ts";
import type { TopologyLifecycleEvidence } from "../src/topology_lifecycle_probe.ts";

test("packaged collector assembles measured 1k 5k and 10k profiles with native heap reads", async () => {
  const window = new Window();
  let now = 0;
  let heapReadCount = 0;
  let disposeCount = 0;
  const report = await collectPackagedTopologyScaleReport({
    identity: {
      sourceFingerprint: "a".repeat(64),
      appFingerprint: "b".repeat(64),
    },
    document: window.document as unknown as Document,
    timer: { schedule: () => 1, cancel() {} },
    clock: { nowMs: () => now },
    async invoke(command) {
      assert.equal(command, "get_packaged_topology_scale_memory");
      heapReadCount += 1;
      return { residentBytes: 10_000 + heapReadCount };
    },
    collectLifecycle: async () => [1_000, 5_000, 10_000].map(lifecycle),
    async createOperationSession() {
      const operation = async () => { now += 1; };
      return {
        operations: {
          mapping: operation,
          query: operation,
          initialLayout: operation,
          hover: operation,
          pan: operation,
          settings: operation,
          resize: operation,
          browserReady: operation,
          editorInput: operation,
          async dispose() { disposeCount += 1; },
        },
        observations: {
          rendererCanvasCount: () => 1,
          browserErrorCount: () => 0,
          unhandledRejectionCount: () => 0,
        },
      };
    },
  });

  assert.equal(report.sourceFingerprint, "a".repeat(64));
  assert.equal(report.appFingerprint, "b".repeat(64));
  assert.deepEqual(report.profiles.map((profile) => profile.nodeCount), [1_000, 5_000, 10_000]);
  assert.equal(report.profiles.every((profile) => profile.sampleCount === 30), true);
  assert.equal(heapReadCount, 816);
  assert.equal(disposeCount, 3);
});

function lifecycle(nodeCount: number): TopologyLifecycleEvidence {
  return {
    nodeCount,
    routeCycleCount: 20,
    resizeSampleCount: 40,
    blankStageCount: 0,
    positionDriftCountAfterResize: 0,
    cameraDriftCountAfterResize: 0,
    pendingTimerCountAfterDispose: 0,
    activeLayoutCountAfterDispose: 0,
    activeRendererCountAfterDispose: 0,
  };
}
