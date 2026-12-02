import assert from "node:assert/strict";
import test from "node:test";

import { createGraphRefreshRequest } from "../src/graph_refresh_contract.ts";
import { createGraphRefreshCoordinator } from "../src/graph_refresh_coordinator.ts";

const REVISION_A = "a".repeat(64);
const REVISION_B = "b".repeat(64);

test("Graph refresh coordinator executes global, local, and home targets", async () => {
  const calls: string[] = [];
  const coordinator = createGraphRefreshCoordinator({
    async refreshGlobal() { calls.push("global"); },
    async refreshLocal(centerDocumentId) { calls.push(`local:${centerDocumentId}`); },
    async refreshHomeSummary() { calls.push("home"); },
    async closeLocalCenter() { calls.push("close"); },
  });
  const generation = coordinator.request(request(REVISION_A), {
    activeLocalCenterId: "doc-center",
  });

  const outcome = await coordinator.runPending();

  assert.equal(generation, 1);
  assert.deepEqual(calls.sort(), ["global", "home", "local:doc-center"]);
  assert.deepEqual(outcome, { state: "Completed", generation: 1 });
});

test("Graph refresh coordinator deduplicates the same durable revision", async () => {
  let globalCalls = 0;
  const coordinator = createGraphRefreshCoordinator(executor({
    async refreshGlobal() { globalCalls += 1; },
  }));
  const first = coordinator.request(request(REVISION_A), {});
  const duplicate = coordinator.request(request(REVISION_A), {});

  await coordinator.runPending();

  assert.equal(first, 1);
  assert.equal(duplicate, 1);
  assert.equal(globalCalls, 1);
});

test("Graph refresh coordinator ignores stale completion and drains the newest request", async () => {
  const started: string[] = [];
  let releaseFirst: (() => void) | undefined;
  const firstGate = new Promise<void>((resolve) => { releaseFirst = resolve; });
  const coordinator = createGraphRefreshCoordinator(executor({
    async refreshGlobal(refreshRequest) {
      started.push(refreshRequest.sourceRevision);
      if (refreshRequest.sourceRevision === REVISION_A) await firstGate;
    },
  }));
  coordinator.request(request(REVISION_A), {});
  const draining = coordinator.runPending();
  await Promise.resolve();
  const newestGeneration = coordinator.request(request(REVISION_B), {});
  releaseFirst?.();

  const outcome = await draining;

  assert.deepEqual(started, [REVISION_A, REVISION_B]);
  assert.equal(newestGeneration, 2);
  assert.deepEqual(outcome, { state: "Completed", generation: 2 });
});

test("Graph refresh coordinator returns a safe failure and keeps verified graph", async () => {
  const coordinator = createGraphRefreshCoordinator(executor({
    async refreshGlobal() {
      throw Object.assign(new Error("/private/document-id"), {
        code: "GRAPH_QUERY_FAILED",
        retryable: true,
      });
    },
  }));
  coordinator.request(request(REVISION_A), {});

  const outcome = await coordinator.runPending();

  assert.deepEqual(outcome, {
    state: "Failed",
    generation: 1,
    errorCode: "GRAPH_QUERY_FAILED",
    retryable: true,
    graphDisposition: "Keep",
  });
  assert.equal(JSON.stringify(outcome).includes("private"), false);
  assert.equal(JSON.stringify(outcome).includes(REVISION_A), false);
});

test("Graph refresh coordinator does not execute pending or late work after disposal", async () => {
  let calls = 0;
  const coordinator = createGraphRefreshCoordinator(executor({
    async refreshGlobal() { calls += 1; },
  }));
  coordinator.request(request(REVISION_A), {});
  coordinator.dispose();

  assert.deepEqual(await coordinator.runPending(), { state: "Disposed" });
  assert.equal(coordinator.request(request(REVISION_B), {}), 1);
  assert.equal(calls, 0);
});

function request(sourceRevision: string) {
  return createGraphRefreshRequest({
    workspaceId: "workspace-1",
    sourceRevision,
    cause: "CurrentVersionCommitted",
    affectedDocumentId: "doc-1",
  });
}

function executor(overrides: Partial<{
  refreshGlobal(request: ReturnType<typeof request>): Promise<void>;
  refreshLocal(centerDocumentId: string): Promise<void>;
  refreshHomeSummary(): Promise<void>;
  closeLocalCenter(): Promise<void>;
}>) {
  return {
    async refreshGlobal(refreshRequest: ReturnType<typeof request>) {
      await overrides.refreshGlobal?.(refreshRequest);
    },
    async refreshLocal(centerDocumentId: string) {
      await overrides.refreshLocal?.(centerDocumentId);
    },
    async refreshHomeSummary() {
      await overrides.refreshHomeSummary?.();
    },
    async closeLocalCenter() {
      await overrides.closeLocalCenter?.();
    },
  };
}
