import assert from "node:assert/strict";
import test from "node:test";

import { createGraphTimelineTickScheduler } from "../src/graph_timeline_tick_scheduler.ts";

test("timeline tick scheduler owns one pending callback and cancels replacement", () => {
  const callbacks = new Map<number, () => void>();
  const cancelled: number[] = [];
  let nextHandle = 0;
  const scheduler = createGraphTimelineTickScheduler({
    schedule(callback) {
      const handle = ++nextHandle;
      callbacks.set(handle, callback);
      return handle;
    },
    cancel(handle) {
      cancelled.push(handle as number);
      callbacks.delete(handle as number);
    },
  });
  const ticks: string[] = [];

  scheduler.request(() => ticks.push("old"), 100);
  scheduler.request(() => ticks.push("current"), 100);
  assert.deepEqual(cancelled, [1]);
  callbacks.get(2)?.();
  assert.deepEqual(ticks, ["current"]);
  scheduler.cancelPending();
  assert.deepEqual(cancelled, [1]);
});

test("timeline tick scheduler disposes pending work and rejects later requests", () => {
  const cancelled: unknown[] = [];
  const scheduler = createGraphTimelineTickScheduler({
    schedule: () => "pending",
    cancel: (handle) => cancelled.push(handle),
  });
  scheduler.request(() => undefined, 250);
  scheduler.dispose();
  scheduler.dispose();

  assert.deepEqual(cancelled, ["pending"]);
  assert.throws(() => scheduler.request(() => undefined, 250), /GRAPH_TIMELINE_SCHEDULER_DISPOSED/);
});
