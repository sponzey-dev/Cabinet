export interface GraphTimelineNode {
  readonly identity: string;
  readonly kind: "document" | "unresolved_link" | "attachment" | "external_link" | "tag";
  readonly createdAtEpochMs?: number;
}

export interface GraphTimelinePlan {
  readonly baselineNodeKeys: readonly string[];
  readonly orderedNodeKeys: readonly string[];
  readonly totalSteps: number;
}

export type GraphTimelinePhase =
  | "Idle"
  | "Playing"
  | "Paused"
  | "Completed"
  | "Cancelled"
  | "Disposed";

export interface GraphTimelineState {
  readonly phase: GraphTimelinePhase;
  readonly cursor: number;
}

export type GraphTimelineEvent =
  | Readonly<{ readonly type: "Play" }>
  | Readonly<{ readonly type: "Tick" }>
  | Readonly<{ readonly type: "Finish" }>
  | Readonly<{ readonly type: "Pause" }>
  | Readonly<{ readonly type: "Resume" }>
  | Readonly<{ readonly type: "Reset" }>
  | Readonly<{ readonly type: "Cancel" }>
  | Readonly<{ readonly type: "Dispose" }>;

export interface GraphTimelineEdge {
  readonly id: string;
  readonly sourceId: string;
  readonly targetId: string;
}

export interface GraphTimelineVisibility {
  readonly visibleNodeKeys: readonly string[];
  readonly visibleEdgeKeys: readonly string[];
}

export function buildGraphTimelinePlan(
  nodes: readonly GraphTimelineNode[],
): GraphTimelinePlan {
  const identities = new Set<string>();
  const baselineNodeKeys: string[] = [];
  const orderedNodes: { readonly identity: string; readonly createdAtEpochMs: number }[] = [];
  for (const node of nodes) {
    if (!node.identity.trim() || identities.has(node.identity)) {
      throw new Error("GRAPH_TIMELINE_NODE_IDENTITY_INVALID");
    }
    identities.add(node.identity);
    if (node.createdAtEpochMs === undefined) {
      baselineNodeKeys.push(node.identity);
      continue;
    }
    if (node.kind !== "document") {
      throw new Error("GRAPH_TIMELINE_CREATION_TIME_KIND_INVALID");
    }
    if (!Number.isSafeInteger(node.createdAtEpochMs) || node.createdAtEpochMs <= 0) {
      throw new Error("GRAPH_TIMELINE_CREATION_TIME_INVALID");
    }
    orderedNodes.push(Object.freeze({
      identity: node.identity,
      createdAtEpochMs: node.createdAtEpochMs,
    }));
  }
  orderedNodes.sort((left, right) =>
    left.createdAtEpochMs - right.createdAtEpochMs
      || compareIdentity(left.identity, right.identity)
  );
  const orderedNodeKeys = orderedNodes.map((node) => node.identity);
  return Object.freeze({
    baselineNodeKeys: Object.freeze(baselineNodeKeys),
    orderedNodeKeys: Object.freeze(orderedNodeKeys),
    totalSteps: orderedNodeKeys.length,
  });
}

export function createIdleGraphTimelineState(
  plan: GraphTimelinePlan,
): GraphTimelineState {
  validatePlan(plan);
  return state("Idle", plan.totalSteps);
}

export function transitionGraphTimeline(
  current: GraphTimelineState,
  event: GraphTimelineEvent,
  plan: GraphTimelinePlan,
): GraphTimelineState {
  validatePlan(plan);
  validateState(current, plan);
  if (current.phase === "Disposed") {
    if (event.type === "Dispose") return current;
    throw new Error("GRAPH_TIMELINE_DISPOSED");
  }
  if (event.type === "Dispose") return state("Disposed", plan.totalSteps);
  if (event.type === "Reset") return createIdleGraphTimelineState(plan);
  if (event.type === "Finish" && (current.phase === "Playing" || current.phase === "Paused")) {
    return state("Completed", plan.totalSteps);
  }
  if (event.type === "Cancel" && (current.phase === "Playing" || current.phase === "Paused")) {
    return state("Cancelled", plan.totalSteps);
  }
  if (event.type === "Play" && (
    current.phase === "Idle"
    || current.phase === "Completed"
    || current.phase === "Cancelled"
  )) {
    return plan.totalSteps === 0 ? state("Completed", 0) : state("Playing", 0);
  }
  if (current.phase === "Playing" && event.type === "Tick") {
    const cursor = Math.min(current.cursor + 1, plan.totalSteps);
    return state(cursor === plan.totalSteps ? "Completed" : "Playing", cursor);
  }
  if (current.phase === "Playing" && event.type === "Pause") {
    return state("Paused", current.cursor);
  }
  if (current.phase === "Paused" && event.type === "Resume") {
    return state("Playing", current.cursor);
  }
  throw new Error("GRAPH_TIMELINE_TRANSITION_INVALID");
}

export function projectGraphTimelineVisibility(
  nodes: readonly GraphTimelineNode[],
  edges: readonly GraphTimelineEdge[],
  plan: GraphTimelinePlan,
  timeline: GraphTimelineState,
): GraphTimelineVisibility {
  validatePlan(plan);
  validateState(timeline, plan);
  const fullGraph = timeline.phase === "Idle"
    || timeline.phase === "Completed"
    || timeline.phase === "Cancelled"
    || timeline.phase === "Disposed";
  const visible = fullGraph
    ? new Set(nodes.map((node) => node.identity))
    : new Set([
      ...plan.baselineNodeKeys,
      ...plan.orderedNodeKeys.slice(0, timeline.cursor),
    ]);
  return Object.freeze({
    visibleNodeKeys: Object.freeze(
      nodes.filter((node) => visible.has(node.identity)).map((node) => node.identity),
    ),
    visibleEdgeKeys: Object.freeze(
      edges
        .filter((edge) => visible.has(edge.sourceId) && visible.has(edge.targetId))
        .map((edge) => edge.id),
    ),
  });
}

function state(phase: GraphTimelinePhase, cursor: number): GraphTimelineState {
  return Object.freeze({ phase, cursor });
}

function validatePlan(plan: GraphTimelinePlan): void {
  if (
    !Number.isSafeInteger(plan.totalSteps)
    || plan.totalSteps < 0
    || plan.totalSteps !== plan.orderedNodeKeys.length
  ) {
    throw new Error("GRAPH_TIMELINE_PLAN_INVALID");
  }
}

function validateState(current: GraphTimelineState, plan: GraphTimelinePlan): void {
  if (
    !Number.isSafeInteger(current.cursor)
    || current.cursor < 0
    || current.cursor > plan.totalSteps
  ) {
    throw new Error("GRAPH_TIMELINE_CURSOR_INVALID");
  }
}

function compareIdentity(left: string, right: string): number {
  return left < right ? -1 : left > right ? 1 : 0;
}
