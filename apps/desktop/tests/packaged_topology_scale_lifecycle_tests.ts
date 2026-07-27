import assert from "node:assert/strict";
import test from "node:test";
import { Window } from "happy-dom";

import {
  collectPackagedTopologyLifecycleProfiles,
  createPackagedTopologyScaleFixture,
} from "../src/packaged_topology_scale_lifecycle.ts";
import type { TopologyLifecycleProbeSession } from "../src/topology_lifecycle_probe.ts";
import type { TopologyRendererModel } from "../src/topology_renderer_port.ts";

test("packaged scale fixture creates deterministic 1k 5k and 10k two-edge topology", () => {
  for (const nodeCount of [1_000, 5_000, 10_000] as const) {
    const first = createPackagedTopologyScaleFixture(nodeCount);
    const second = createPackagedTopologyScaleFixture(nodeCount);
    assert.equal(first.nodes.length, nodeCount);
    assert.equal(first.edges.length, nodeCount * 2);
    assert.deepEqual(first.nodes[0], second.nodes[0]);
    assert.deepEqual(first.nodes.at(-1), second.nodes.at(-1));
    assert.deepEqual(first.edges[0], second.edges[0]);
    assert.deepEqual(first.edges.at(-1), second.edges.at(-1));
    assert.ok(first.nodes.every((node) => !node.title.includes("/") && !node.title.includes(".md")));
  }
});

test("packaged lifecycle profiles reuse three fixtures across sixty measured sessions", async () => {
  const window = new Window();
  const sessions: FakeSession[] = [];
  const models = new Set<TopologyRendererModel>();
  const evidence = await collectPackagedTopologyLifecycleProfiles({
    document: window.document as unknown as Document,
    timer: { schedule: () => 1, cancel() {} },
    createSession(nodeCount, cycle, model) {
      models.add(model);
      const session = new FakeSession();
      sessions.push(session);
      assert.equal(model.nodes.length, nodeCount);
      assert.ok(cycle >= 0 && cycle < 20);
      return session;
    },
  });

  assert.equal(sessions.length, 60);
  assert.equal(models.size, 3);
  assert.deepEqual(evidence.map((profile) => [
    profile.nodeCount,
    profile.routeCycleCount,
    profile.resizeSampleCount,
    profile.blankStageCount,
  ]), [
    [1_000, 20, 40, 0],
    [5_000, 20, 40, 0],
    [10_000, 20, 40, 0],
  ]);
  assert.ok(sessions.every((session) => session.disposeCount === 1));
});

class FakeSession implements TopologyLifecycleProbeSession {
  disposeCount = 0;
  async mount(): Promise<void> {}
  snapshot() {
    return { stageVisible: true, positionFingerprint: "stable-position", cameraFingerprint: "stable-camera" };
  }
  resize(): void {}
  dispose(): void { this.disposeCount += 1; }
  resourceSnapshot() {
    return { pendingTimerCount: 0, activeLayoutCount: 0, activeRendererCount: 0 };
  }
}
