export type GraphLoadPhase =
  | "Idle"
  | "LoadingFirstPage"
  | "LoadingNextPage"
  | "Complete"
  | "RefreshQueued"
  | "Refreshing"
  | "Stale"
  | "IncompleteCapacity"
  | "Failed"
  | "Disposed";

export interface GraphLoadState {
  readonly phase: GraphLoadPhase;
  readonly generation: number;
  readonly hasVerifiedGraph: boolean;
  readonly errorCode?: string;
  readonly retryable?: boolean;
}

export type GraphLoadEvent =
  | Readonly<{ readonly type: "LoadRequested" }>
  | Readonly<{ readonly type: "PageLoaded"; readonly generation: number; readonly complete: boolean }>
  | Readonly<{ readonly type: "SnapshotChanged"; readonly generation: number }>
  | Readonly<{ readonly type: "CapacityExceeded"; readonly generation: number }>
  | Readonly<{ readonly type: "LoadFailed"; readonly generation: number; readonly errorCode: string; readonly retryable: boolean }>
  | Readonly<{ readonly type: "RefreshRequested" }>
  | Readonly<{ readonly type: "RefreshStarted" }>
  | Readonly<{ readonly type: "RefreshSucceeded"; readonly generation: number; readonly complete: boolean }>
  | Readonly<{ readonly type: "RefreshFailed"; readonly generation: number; readonly errorCode: string; readonly retryable: boolean }>
  | Readonly<{ readonly type: "RetryRequested" }>
  | Readonly<{ readonly type: "DisposeRequested" }>;

export type GraphLoadCommandType =
  | "None"
  | "QueryFirstPage"
  | "QueryNextPage"
  | "ScheduleRefresh"
  | "CancelPending";

export interface GraphLoadCommand {
  readonly type: GraphLoadCommandType;
  readonly generation?: number;
  readonly graphDisposition: "Keep" | "Replace";
}

export interface GraphLoadTransition {
  readonly state: GraphLoadState;
  readonly command: GraphLoadCommand;
}

const NONE: GraphLoadCommand = Object.freeze({
  type: "None",
  graphDisposition: "Keep",
});

export function createGraphLoadState(): GraphLoadState {
  return Object.freeze({
    phase: "Idle",
    generation: 0,
    hasVerifiedGraph: false,
  });
}

export function transitionGraphLoadState(
  state: GraphLoadState,
  event: GraphLoadEvent,
): GraphLoadTransition {
  if (state.phase === "Disposed") return result(state);
  if (event.type === "DisposeRequested") {
    return result(
      nextState("Disposed", state.generation + 1, state.hasVerifiedGraph),
      command("CancelPending", state.generation + 1, "Keep"),
    );
  }
  if (hasGeneration(event) && event.generation !== state.generation) return result(state);

  switch (event.type) {
    case "LoadRequested": {
      const generation = state.generation + 1;
      return result(
        nextState("LoadingFirstPage", generation, state.hasVerifiedGraph),
        command("QueryFirstPage", generation, "Keep"),
      );
    }
    case "PageLoaded":
      if (state.phase !== "LoadingFirstPage" && state.phase !== "LoadingNextPage") return result(state);
      return event.complete
        ? result(nextState("Complete", state.generation, true), command("None", undefined, "Replace"))
        : result(
          nextState("LoadingNextPage", state.generation, true),
          command("QueryNextPage", state.generation, "Replace"),
        );
    case "SnapshotChanged": {
      if (state.phase !== "LoadingFirstPage" && state.phase !== "LoadingNextPage") return result(state);
      const generation = state.generation + 1;
      return result(
        nextState("LoadingFirstPage", generation, state.hasVerifiedGraph),
        command("QueryFirstPage", generation, "Keep"),
      );
    }
    case "CapacityExceeded":
      if (state.phase !== "LoadingFirstPage" && state.phase !== "LoadingNextPage") return result(state);
      return result(
        nextState("IncompleteCapacity", state.generation, state.hasVerifiedGraph),
        command("None", undefined, "Keep"),
      );
    case "LoadFailed":
      if (state.phase !== "LoadingFirstPage" && state.phase !== "LoadingNextPage") return result(state);
      return failed(state, event.errorCode, event.retryable);
    case "RefreshRequested": {
      const generation = state.generation + 1;
      return result(
        nextState("RefreshQueued", generation, state.hasVerifiedGraph),
        command("ScheduleRefresh", generation, "Keep"),
      );
    }
    case "RefreshStarted":
      if (state.phase !== "RefreshQueued") return result(state);
      return result(nextState("Refreshing", state.generation, state.hasVerifiedGraph));
    case "RefreshSucceeded":
      if (state.phase !== "Refreshing") return result(state);
      return event.complete
        ? result(nextState("Complete", state.generation, true), command("None", undefined, "Replace"))
        : result(
          nextState("LoadingNextPage", state.generation, true),
          command("QueryNextPage", state.generation, "Replace"),
        );
    case "RefreshFailed":
      if (state.phase !== "Refreshing") return result(state);
      return failed(state, event.errorCode, event.retryable);
    case "RetryRequested": {
      if (!["Stale", "IncompleteCapacity", "Failed"].includes(state.phase)) return result(state);
      const generation = state.generation + 1;
      return state.hasVerifiedGraph
        ? result(
          nextState("RefreshQueued", generation, true),
          command("ScheduleRefresh", generation, "Keep"),
        )
        : result(
          nextState("LoadingFirstPage", generation, false),
          command("QueryFirstPage", generation, "Keep"),
        );
    }
  }
}

function failed(state: GraphLoadState, errorCode: string, retryable: boolean): GraphLoadTransition {
  const phase = state.hasVerifiedGraph ? "Stale" : "Failed";
  return result(Object.freeze({
    ...nextState(phase, state.generation, state.hasVerifiedGraph),
    errorCode: safeErrorCode(errorCode),
    retryable,
  }));
}

function safeErrorCode(value: string): string {
  return /^[A-Z][A-Z0-9_.]{0,95}$/.test(value) ? value : "GRAPH_OPERATION_FAILED";
}

function hasGeneration(
  event: GraphLoadEvent,
): event is Extract<GraphLoadEvent, { readonly generation: number }> {
  return "generation" in event;
}

function nextState(
  phase: GraphLoadPhase,
  generation: number,
  hasVerifiedGraph: boolean,
): GraphLoadState {
  return Object.freeze({ phase, generation, hasVerifiedGraph });
}

function command(
  type: GraphLoadCommandType,
  generation: number | undefined,
  graphDisposition: GraphLoadCommand["graphDisposition"],
): GraphLoadCommand {
  return Object.freeze({
    type,
    ...(generation === undefined ? {} : { generation }),
    graphDisposition,
  });
}

function result(state: GraphLoadState, nextCommand: GraphLoadCommand = NONE): GraphLoadTransition {
  return Object.freeze({ state, command: nextCommand });
}
