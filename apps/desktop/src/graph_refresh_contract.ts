const GRAPH_REFRESH_CAUSES = Object.freeze([
  "DocumentCreated",
  "CurrentVersionCommitted",
  "DerivedTitleChanged",
  "DocumentDeleted",
  "LinkProjectionReplaced",
  "AssetAssociationChanged",
  "ProjectionRepaired",
] as const);

export type GraphRefreshCause = typeof GRAPH_REFRESH_CAUSES[number];

export interface GraphRefreshRequest {
  readonly workspaceId: string;
  readonly sourceRevision: string;
  readonly cause: GraphRefreshCause;
  readonly affectedDocumentId?: string;
}

export interface GraphRefreshDecision {
  readonly refreshGlobal: true;
  readonly refreshHomeSummary: true;
  readonly refreshLocalCenter?: string;
  readonly closeLocalCenter: boolean;
  readonly invalidateAppearanceOnly: false;
}

export interface GraphRefreshQueue {
  readonly generation: number;
  readonly pending?: GraphRefreshRequest;
}

export class GraphRefreshContractError extends Error {
  readonly code: "GRAPH_REFRESH_CAUSE_INVALID" | "GRAPH_REFRESH_IDENTITY_INVALID";

  constructor(code: GraphRefreshContractError["code"]) {
    super(code);
    this.name = "GraphRefreshContractError";
    this.code = code;
  }
}

export function createGraphRefreshRequest(input: {
  readonly workspaceId: string;
  readonly sourceRevision: string;
  readonly cause: GraphRefreshCause;
  readonly affectedDocumentId?: string;
}): GraphRefreshRequest {
  if (!GRAPH_REFRESH_CAUSES.includes(input.cause)) {
    throw new GraphRefreshContractError("GRAPH_REFRESH_CAUSE_INVALID");
  }
  const workspaceId = safeIdentity(input.workspaceId);
  const sourceRevision = safeIdentity(input.sourceRevision);
  const affectedDocumentId = input.affectedDocumentId === undefined
    ? undefined
    : safeIdentity(input.affectedDocumentId);
  if (!workspaceId || !sourceRevision
    || input.affectedDocumentId !== undefined && !affectedDocumentId) {
    throw new GraphRefreshContractError("GRAPH_REFRESH_IDENTITY_INVALID");
  }
  return Object.freeze({
    workspaceId,
    sourceRevision,
    cause: input.cause,
    ...(affectedDocumentId ? { affectedDocumentId } : {}),
  });
}

export function decideGraphRefreshTargets(
  request: GraphRefreshRequest,
  context: Readonly<{ readonly activeLocalCenterId?: string }>,
): GraphRefreshDecision {
  const activeLocalCenterId = context.activeLocalCenterId?.trim();
  const closesCenter = request.cause === "DocumentDeleted"
    && request.affectedDocumentId === activeLocalCenterId;
  return Object.freeze({
    refreshGlobal: true,
    refreshHomeSummary: true,
    ...(!activeLocalCenterId || closesCenter ? {} : { refreshLocalCenter: activeLocalCenterId }),
    closeLocalCenter: closesCenter,
    invalidateAppearanceOnly: false,
  });
}

export function createGraphRefreshQueue(): GraphRefreshQueue {
  return Object.freeze({ generation: 0 });
}

export function enqueueGraphRefreshRequest(
  queue: GraphRefreshQueue,
  request: GraphRefreshRequest,
): GraphRefreshQueue {
  if (queue.pending?.workspaceId === request.workspaceId
    && queue.pending.sourceRevision === request.sourceRevision) {
    return queue;
  }
  return Object.freeze({
    generation: queue.generation + 1,
    pending: request,
  });
}

export function completeGraphRefreshRequest(
  queue: GraphRefreshQueue,
  generation: number,
): GraphRefreshQueue {
  if (generation !== queue.generation || queue.pending === undefined) return queue;
  return Object.freeze({ generation: queue.generation });
}

function safeIdentity(value: string): string | undefined {
  const trimmed = value.trim();
  if (!trimmed || trimmed.length > 256 || /[\u0000-\u001f\u007f]/.test(trimmed)) return undefined;
  return trimmed;
}
