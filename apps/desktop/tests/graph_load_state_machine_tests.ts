import assert from "node:assert/strict";
import test from "node:test";

import {
  createGraphLoadState,
  transitionGraphLoadState,
} from "../src/graph_load_state_machine.ts";

test("Graph load state queries pages until an authoritative complete result", () => {
  const first = transitionGraphLoadState(createGraphLoadState(), { type: "LoadRequested" });
  assert.deepEqual(first, {
    state: { phase: "LoadingFirstPage", generation: 1, hasVerifiedGraph: false },
    command: { type: "QueryFirstPage", generation: 1, graphDisposition: "Keep" },
  });

  const next = transitionGraphLoadState(first.state, {
    type: "PageLoaded",
    generation: 1,
    complete: false,
  });
  assert.equal(next.state.phase, "LoadingNextPage");
  assert.equal(next.state.hasVerifiedGraph, true);
  assert.equal(next.command.type, "QueryNextPage");

  const complete = transitionGraphLoadState(next.state, {
    type: "PageLoaded",
    generation: 1,
    complete: true,
  });
  assert.equal(complete.state.phase, "Complete");
  assert.equal(complete.command.graphDisposition, "Replace");
});

test("Graph load state restarts a changed snapshot without applying mixed pages", () => {
  const loading = {
    phase: "LoadingNextPage" as const,
    generation: 4,
    hasVerifiedGraph: true,
  };
  const restarted = transitionGraphLoadState(loading, {
    type: "SnapshotChanged",
    generation: 4,
  });

  assert.deepEqual(restarted, {
    state: { phase: "LoadingFirstPage", generation: 5, hasVerifiedGraph: true },
    command: { type: "QueryFirstPage", generation: 5, graphDisposition: "Keep" },
  });
});

test("Graph load state exposes capacity as incomplete and preserves verified data", () => {
  const limited = transitionGraphLoadState({
    phase: "LoadingNextPage",
    generation: 2,
    hasVerifiedGraph: true,
  }, {
    type: "CapacityExceeded",
    generation: 2,
  });

  assert.equal(limited.state.phase, "IncompleteCapacity");
  assert.equal(limited.state.hasVerifiedGraph, true);
  assert.equal(limited.command.graphDisposition, "Keep");
});

test("Graph refresh coalesces requests and maps failure to stale when verified data exists", () => {
  const queued = transitionGraphLoadState({
    phase: "Complete",
    generation: 3,
    hasVerifiedGraph: true,
  }, { type: "RefreshRequested" });
  assert.equal(queued.state.phase, "RefreshQueued");
  assert.equal(queued.command.type, "ScheduleRefresh");

  const refreshing = transitionGraphLoadState(queued.state, { type: "RefreshStarted" });
  const coalesced = transitionGraphLoadState(refreshing.state, { type: "RefreshRequested" });
  assert.equal(coalesced.state.phase, "RefreshQueued");
  assert.equal(coalesced.state.generation, refreshing.state.generation + 1);
  assert.equal(coalesced.command.type, "ScheduleRefresh");

  const staleCompletion = transitionGraphLoadState(coalesced.state, {
    type: "RefreshFailed",
    generation: refreshing.state.generation,
    errorCode: "GRAPH_REFRESH_FAILED",
    retryable: true,
  });
  assert.strictEqual(staleCompletion.state, coalesced.state);

  const latest = transitionGraphLoadState(coalesced.state, { type: "RefreshStarted" });
  const failed = transitionGraphLoadState(latest.state, {
    type: "RefreshFailed",
    generation: latest.state.generation,
    errorCode: "GRAPH_REFRESH_FAILED",
    retryable: true,
  });
  assert.equal(failed.state.phase, "Stale");
  assert.equal(failed.state.errorCode, "GRAPH_REFRESH_FAILED");
  assert.equal(failed.command.graphDisposition, "Keep");
});

test("Graph load retry preserves verified data and starts a new generation", () => {
  const retry = transitionGraphLoadState({
    phase: "Stale",
    generation: 8,
    hasVerifiedGraph: true,
    errorCode: "GRAPH_REFRESH_FAILED",
    retryable: true,
  }, { type: "RetryRequested" });

  assert.equal(retry.state.phase, "RefreshQueued");
  assert.equal(retry.state.generation, 9);
  assert.equal(retry.command.type, "ScheduleRefresh");
  assert.equal(retry.command.graphDisposition, "Keep");
});

test("Graph load state ignores stale completions and all events after disposal", () => {
  const loading = {
    phase: "LoadingFirstPage" as const,
    generation: 2,
    hasVerifiedGraph: false,
  };
  const stale = transitionGraphLoadState(loading, {
    type: "PageLoaded",
    generation: 1,
    complete: true,
  });
  assert.strictEqual(stale.state, loading);
  assert.equal(stale.command.type, "None");

  const disposed = transitionGraphLoadState(loading, { type: "DisposeRequested" });
  assert.equal(disposed.state.phase, "Disposed");
  assert.equal(disposed.command.type, "CancelPending");

  const ignored = transitionGraphLoadState(disposed.state, { type: "LoadRequested" });
  assert.strictEqual(ignored.state, disposed.state);
  assert.equal(ignored.command.type, "None");
});

test("Graph refresh failure without verified data is a hard failure", () => {
  const failed = transitionGraphLoadState({
    phase: "Refreshing",
    generation: 1,
    hasVerifiedGraph: false,
  }, {
    type: "RefreshFailed",
    generation: 1,
    errorCode: "GRAPH_REFRESH_FAILED",
    retryable: false,
  });

  assert.equal(failed.state.phase, "Failed");
  assert.equal(failed.state.hasVerifiedGraph, false);
});
