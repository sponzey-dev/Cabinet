import assert from "node:assert/strict";
import test from "node:test";

import {
  collectTopologyLifecycleEvidence,
  type TopologyLifecycleProbeSession,
} from "../src/topology_lifecycle_probe.ts";

test("lifecycle probe measures 1k 5k and 10k over twenty route sessions", async () => {
  const sessions: FakeSession[] = [];
  const evidence = await collectTopologyLifecycleEvidence({
    nodeCounts: [1_000, 5_000, 10_000],
    routeCycleCount: 20,
    viewports: [
      { width: 900, height: 600, pixelRatio: 2 },
      { width: 1_280, height: 720, pixelRatio: 2 },
    ],
    createSession(nodeCount, cycle) {
      const session = new FakeSession(nodeCount, cycle);
      sessions.push(session);
      return session;
    },
  });

  assert.equal(sessions.length, 60);
  assert.deepEqual(evidence.map((profile) => ({
    nodeCount: profile.nodeCount,
    routeCycleCount: profile.routeCycleCount,
    resizeSampleCount: profile.resizeSampleCount,
    blankStageCount: profile.blankStageCount,
    positionDriftCountAfterResize: profile.positionDriftCountAfterResize,
    cameraDriftCountAfterResize: profile.cameraDriftCountAfterResize,
    pendingTimerCountAfterDispose: profile.pendingTimerCountAfterDispose,
    activeLayoutCountAfterDispose: profile.activeLayoutCountAfterDispose,
    activeRendererCountAfterDispose: profile.activeRendererCountAfterDispose,
  })), [1_000, 5_000, 10_000].map((nodeCount) => ({
    nodeCount,
    routeCycleCount: 20,
    resizeSampleCount: 40,
    blankStageCount: 0,
    positionDriftCountAfterResize: 0,
    cameraDriftCountAfterResize: 0,
    pendingTimerCountAfterDispose: 0,
    activeLayoutCountAfterDispose: 0,
    activeRendererCountAfterDispose: 0,
  })));
  assert.ok(sessions.every((session) => session.disposeCount === 1));
});

test("lifecycle probe records drift and disposes a session that fails during resize", async () => {
  const drift = new FakeSession(1_000, 0);
  drift.positionDrift = true;
  drift.cameraDrift = true;
  drift.stageVisible = false;
  drift.resources = { pendingTimerCount: 1, activeLayoutCount: 2, activeRendererCount: 3 };
  const measured = await collectTopologyLifecycleEvidence({
    nodeCounts: [1_000],
    routeCycleCount: 1,
    viewports: [{ width: 800, height: 500, pixelRatio: 1 }],
    createSession: () => drift,
  });
  assert.deepEqual(measured[0], {
    nodeCount: 1_000,
    routeCycleCount: 1,
    resizeSampleCount: 1,
    blankStageCount: 2,
    positionDriftCountAfterResize: 1,
    cameraDriftCountAfterResize: 1,
    pendingTimerCountAfterDispose: 1,
    activeLayoutCountAfterDispose: 2,
    activeRendererCountAfterDispose: 3,
  });

  const failed = new FakeSession(1_000, 0);
  failed.failResize = true;
  await assert.rejects(() => collectTopologyLifecycleEvidence({
    nodeCounts: [1_000],
    routeCycleCount: 1,
    viewports: [{ width: 800, height: 500, pixelRatio: 1 }],
    createSession: () => failed,
  }), /TOPOLOGY_LIFECYCLE_PROBE_FAILED/);
  assert.equal(failed.disposeCount, 1);
});

test("lifecycle probe rejects invalid measurement dimensions before creating a session", async () => {
  let createCount = 0;
  await assert.rejects(() => collectTopologyLifecycleEvidence({
    nodeCounts: [0],
    routeCycleCount: 20,
    viewports: [{ width: 800, height: 500, pixelRatio: 1 }],
    createSession: () => {
      createCount += 1;
      return new FakeSession(1_000, 0);
    },
  }), /TOPOLOGY_LIFECYCLE_NODE_COUNT_INVALID/);
  assert.equal(createCount, 0);
});

class FakeSession implements TopologyLifecycleProbeSession {
  readonly nodeCount: number;
  readonly cycle: number;
  disposeCount = 0;
  positionDrift = false;
  cameraDrift = false;
  stageVisible = true;
  failResize = false;
  resources = { pendingTimerCount: 0, activeLayoutCount: 0, activeRendererCount: 0 };
  private resized = false;

  constructor(nodeCount: number, cycle: number) {
    this.nodeCount = nodeCount;
    this.cycle = cycle;
  }
  async mount(): Promise<void> {}
  snapshot() {
    return {
      stageVisible: this.stageVisible,
      positionFingerprint: this.positionDrift && this.resized ? "position-b" : "position-a",
      cameraFingerprint: this.cameraDrift && this.resized ? "camera-b" : "camera-a",
    };
  }
  resize(): void {
    if (this.failResize) throw new Error("resize failed");
    this.resized = true;
  }
  dispose(): void { this.disposeCount += 1; }
  resourceSnapshot() { return this.resources; }
}
