export interface GraphTimelineTimerPort {
  schedule(callback: () => void, delayMs: number): unknown;
  cancel(handle: unknown): void;
}

export interface GraphTimelineTickScheduler {
  request(callback: () => void, delayMs: number): void;
  cancelPending(): void;
  dispose(): void;
}

export function createGraphTimelineTickScheduler(
  timer: GraphTimelineTimerPort,
): GraphTimelineTickScheduler {
  let pending: unknown;
  let disposed = false;
  const cancelPending = () => {
    if (pending === undefined) return;
    const handle = pending;
    pending = undefined;
    timer.cancel(handle);
  };
  return Object.freeze({
    request(callback, delayMs) {
      if (disposed) throw new Error("GRAPH_TIMELINE_SCHEDULER_DISPOSED");
      if (!Number.isFinite(delayMs) || delayMs < 0) {
        throw new Error("GRAPH_TIMELINE_TICK_DELAY_INVALID");
      }
      cancelPending();
      pending = timer.schedule(() => {
        pending = undefined;
        if (!disposed) callback();
      }, delayMs);
    },
    cancelPending,
    dispose() {
      if (disposed) return;
      disposed = true;
      cancelPending();
    },
  });
}
