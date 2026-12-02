import {
  completeGraphRefreshRequest,
  createGraphRefreshQueue,
  decideGraphRefreshTargets,
  enqueueGraphRefreshRequest,
  type GraphRefreshQueue,
  type GraphRefreshRequest,
} from "./graph_refresh_contract.ts";

export interface GraphRefreshExecutor {
  refreshGlobal(request: GraphRefreshRequest): Promise<void>;
  refreshLocal(centerDocumentId: string, request: GraphRefreshRequest): Promise<void>;
  refreshHomeSummary(request: GraphRefreshRequest): Promise<void>;
  closeLocalCenter(request: GraphRefreshRequest): Promise<void>;
}

export type GraphRefreshCoordinatorOutcome =
  | Readonly<{ readonly state: "Idle" }>
  | Readonly<{ readonly state: "Completed"; readonly generation: number }>
  | Readonly<{
    readonly state: "Failed";
    readonly generation: number;
    readonly errorCode: string;
    readonly retryable: boolean;
    readonly graphDisposition: "Keep";
  }>
  | Readonly<{ readonly state: "Disposed" }>;

export interface GraphRefreshCoordinator {
  request(
    request: GraphRefreshRequest,
    context: Readonly<{ readonly activeLocalCenterId?: string }>,
  ): number;
  runPending(): Promise<GraphRefreshCoordinatorOutcome>;
  dispose(): void;
}

export function createGraphRefreshCoordinator(
  executor: GraphRefreshExecutor,
): GraphRefreshCoordinator {
  let queue: GraphRefreshQueue = createGraphRefreshQueue();
  let latestContext: Readonly<{ readonly activeLocalCenterId?: string }> = Object.freeze({});
  let draining: Promise<GraphRefreshCoordinatorOutcome> | undefined;
  let activeGeneration: number | undefined;
  let rerunAfterDrain = false;
  let disposed = false;

  const drain = async (): Promise<GraphRefreshCoordinatorOutcome> => {
    while (!disposed && queue.pending) {
      const generation = queue.generation;
      activeGeneration = generation;
      const request = queue.pending;
      const decision = decideGraphRefreshTargets(request, latestContext);
      try {
        const work: Promise<void>[] = [
          executor.refreshGlobal(request),
          executor.refreshHomeSummary(request),
        ];
        if (decision.closeLocalCenter) {
          work.push(executor.closeLocalCenter(request));
        } else if (decision.refreshLocalCenter) {
          work.push(executor.refreshLocal(decision.refreshLocalCenter, request));
        }
        await Promise.all(work);
      } catch (error) {
        if (disposed) return Object.freeze({ state: "Disposed" });
        if (queue.generation !== generation) continue;
        const failure = safeFailure(error);
        return Object.freeze({
          state: "Failed",
          generation,
          ...failure,
          graphDisposition: "Keep",
        });
      }
      if (disposed) return Object.freeze({ state: "Disposed" });
      if (queue.generation !== generation) continue;
      queue = completeGraphRefreshRequest(queue, generation);
      return Object.freeze({ state: "Completed", generation });
    }
    return disposed
      ? Object.freeze({ state: "Disposed" })
      : Object.freeze({ state: "Idle" });
  };

  const runPending = (): Promise<GraphRefreshCoordinatorOutcome> => {
    if (draining) return draining;
    draining = drain().finally(() => {
      draining = undefined;
      activeGeneration = undefined;
      const shouldRerun = rerunAfterDrain;
      rerunAfterDrain = false;
      if (!disposed && shouldRerun && queue.pending) void runPending();
    });
    return draining;
  };

  return Object.freeze({
    request(request, context) {
      if (disposed) return queue.generation;
      const next = enqueueGraphRefreshRequest(queue, request);
      queue = next;
      latestContext = Object.freeze({ ...context });
      if (draining && next.generation !== activeGeneration) rerunAfterDrain = true;
      return next.generation;
    },
    runPending,
    dispose() {
      disposed = true;
    },
  });
}

function safeFailure(error: unknown): { readonly errorCode: string; readonly retryable: boolean } {
  if (typeof error === "object" && error !== null
    && "code" in error && typeof error.code === "string"
    && /^[A-Z][A-Z0-9_.]{0,95}$/.test(error.code)
    && "retryable" in error && typeof error.retryable === "boolean") {
    return Object.freeze({ errorCode: error.code, retryable: error.retryable });
  }
  return Object.freeze({ errorCode: "GRAPH_REFRESH_FAILED", retryable: false });
}
