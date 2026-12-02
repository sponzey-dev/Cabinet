import {
  LocalDesktopCommandClientError,
  createKnowledgeGraphQuery,
  type KnowledgeGraphEdgeView,
  type KnowledgeGraphNodeView,
  type KnowledgeGraphView,
  type LocalDesktopCommandClient,
} from "@sponzey-cabinet/client-core";
import { findWikilinkDecorations } from "@sponzey-cabinet/editor";
import type {
  DesktopProjectionFreshnessView,
  DesktopProjectionTransport,
} from "./tauri_projection_transport.ts";
import type { DesktopGlobalGraphClient, DesktopGlobalGraphView } from "./tauri_global_graph_transport.ts";
import {
  createGraphLoadState,
  transitionGraphLoadState,
  type GraphLoadState,
} from "./graph_load_state_machine.ts";

const GLOBAL_GRAPH_PAGE_POLICY = Object.freeze({
  projectionLimit: 1_000,
  nodeLimit: 1_000,
  edgeLimit: 2_000,
  sessionNodeLimit: 10_000,
  sessionEdgeLimit: 20_000,
});

export const HOME_GRAPH_PROJECTION_LIMIT = 1_000;

export type DesktopGraphSurfaceState = "Idle" | "Loading" | "Ready" | "Empty" | "Stale" | "Repairing" | "Failed";

export interface DesktopGraphQueryState {
  readonly scope: "local" | "global";
  readonly globalCursor?: string;
  readonly centerDocumentId?: string;
  readonly depth: 1 | 2;
  readonly direction: "incoming" | "outgoing" | "both";
  readonly includeUnresolved: boolean;
  readonly includeAssets: boolean;
  readonly showOrphans: boolean;
  readonly existingDocumentsOnly: boolean;
  readonly nodeLimit: number;
  readonly edgeLimit: number;
}

export interface DesktopGraphSurfaceSnapshot {
  readonly state: DesktopGraphSurfaceState;
  readonly workspaceId: string;
  readonly generation: number;
  readonly query: DesktopGraphQueryState;
  readonly graph?: DesktopGraphView;
  readonly selectedNodeId?: string;
  readonly errorCode?: string;
  readonly retryable?: boolean;
  readonly freshness?: DesktopProjectionFreshnessView;
  readonly globalLoadState?: GraphLoadState;
}

export function createDesktopGraphSnapshot(workspaceId: string): DesktopGraphSurfaceSnapshot {
  return Object.freeze({
    state: "Idle",
    workspaceId,
    generation: 0,
    globalLoadState: createGraphLoadState(),
    query: Object.freeze({
      depth: 1,
      scope: "global",
      direction: "both",
      includeUnresolved: true,
      includeAssets: false,
      showOrphans: true,
      existingDocumentsOnly: true,
      nodeLimit: 120,
      edgeLimit: 240,
    }),
  });
}

export function requestDesktopGraphLoad(
  snapshot: DesktopGraphSurfaceSnapshot,
  patch: Partial<DesktopGraphQueryState>,
): DesktopGraphSurfaceSnapshot {
  const patchWithScope = patch.scope === undefined && patch.centerDocumentId?.trim()
    ? { ...patch, scope: "local" as const }
    : patch;
  const nextQuery = { ...snapshot.query, ...patchWithScope };
  const resetsGlobalPage = nextQuery.scope === "global" && (
    snapshot.query.scope !== "global"
    || patch.includeUnresolved !== undefined && patch.includeUnresolved !== snapshot.query.includeUnresolved
    || patch.includeAssets !== undefined && patch.includeAssets !== snapshot.query.includeAssets
    || patch.showOrphans !== undefined && patch.showOrphans !== snapshot.query.showOrphans
    || patch.existingDocumentsOnly !== undefined
      && patch.existingDocumentsOnly !== snapshot.query.existingDocumentsOnly
  );
  const query = Object.freeze({
    ...nextQuery,
    ...(resetsGlobalPage ? { globalCursor: undefined } : {}),
  });
  const globalLoadState = query.scope === "global"
    ? nextRequestedGlobalLoadState(snapshot, query)
    : snapshot.globalLoadState;
  if (query.scope !== "global" && !query.centerDocumentId?.trim()) {
    return Object.freeze({
      ...snapshot,
      state: "Empty",
      generation: snapshot.generation + 1,
      query,
      graph: undefined,
      selectedNodeId: undefined,
      errorCode: undefined,
      retryable: undefined,
      globalLoadState,
    });
  }
  return Object.freeze({
    ...snapshot,
    state: "Loading",
    generation: snapshot.generation + 1,
    query,
    graph: resetsGlobalPage ? undefined : snapshot.graph,
    selectedNodeId: resetsGlobalPage ? undefined : snapshot.selectedNodeId,
    errorCode: undefined,
    retryable: undefined,
    globalLoadState,
  });
}

function nextRequestedGlobalLoadState(
  snapshot: DesktopGraphSurfaceSnapshot,
  query: DesktopGraphQueryState,
): GraphLoadState {
  const current = snapshot.globalLoadState ?? createGraphLoadState();
  if (query.globalCursor && current.phase === "LoadingNextPage") return current;
  return transitionGraphLoadState(current, { type: "LoadRequested" }).state;
}

export async function loadDesktopKnowledgeGraph(
  client: Pick<LocalDesktopCommandClient, "getKnowledgeGraph">,
  loading: DesktopGraphSurfaceSnapshot,
): Promise<DesktopGraphSurfaceSnapshot> {
  const centerDocumentId = loading.query.centerDocumentId;
  if (loading.state !== "Loading" || !centerDocumentId) return loading;
  try {
    const graph = await client.getKnowledgeGraph(createKnowledgeGraphQuery(
      loading.workspaceId,
      centerDocumentId,
      loading.query,
    ));
    return applyDesktopGraphResult(loading, loading.generation, graph);
  } catch (error) {
    const mapped = error instanceof LocalDesktopCommandClientError
      ? { code: error.code, retryable: error.retryable }
      : { code: "COMMAND_BRIDGE_FAILED", retryable: false };
    return applyDesktopGraphFailure(loading, loading.generation, mapped.code, mapped.retryable);
  }
}

export async function loadDesktopGlobalKnowledgeGraph(
  client: DesktopGlobalGraphClient,
  loading: DesktopGraphSurfaceSnapshot,
  projectionLimit: number = GLOBAL_GRAPH_PAGE_POLICY.projectionLimit,
): Promise<DesktopGraphSurfaceSnapshot> {
  if (loading.state !== "Loading" || loading.query.scope !== "global") return loading;
  try {
    const graph = await client.getGlobalGraph({
      workspaceId: loading.workspaceId,
      ...(loading.query.globalCursor ? { cursor: loading.query.globalCursor } : {}),
      includeUnresolved: loading.query.includeUnresolved,
      includeAssets: loading.query.includeAssets,
      showOrphans: loading.query.showOrphans,
      existingDocumentsOnly: loading.query.existingDocumentsOnly,
      projectionLimit,
      nodeLimit: GLOBAL_GRAPH_PAGE_POLICY.nodeLimit,
      edgeLimit: GLOBAL_GRAPH_PAGE_POLICY.edgeLimit,
    });
    const isContinuation = loading.query.globalCursor !== undefined
      && loading.query.globalCursor === loading.graph?.nextCursor;
    const merged = mergeGlobalGraphPage(isContinuation ? loading.graph : undefined, graph);
    if (typeof merged === "string") {
      return applyDesktopGlobalGraphFailure(
        loading,
        loading.generation,
        merged === "limit_exceeded"
          ? "GLOBAL_GRAPH_SESSION_LIMIT_EXCEEDED"
          : merged === "snapshot_changed"
            ? "GLOBAL_GRAPH_SNAPSHOT_CHANGED"
            : "GLOBAL_GRAPH_PAGE_CONFLICT",
        false,
      );
    }
    return applyDesktopGraphResult(loading, loading.generation, merged);
  } catch (error) {
    const mapped = safeProjectionError(error);
    return applyDesktopGlobalGraphFailure(loading, loading.generation, mapped.code, mapped.retryable);
  }
}

export async function loadDesktopGlobalKnowledgeGraphToCompletion(
  client: DesktopGlobalGraphClient,
  loading: DesktopGraphSurfaceSnapshot,
  projectionLimit: number = GLOBAL_GRAPH_PAGE_POLICY.projectionLimit,
  pageLimit: number = 128,
): Promise<DesktopGraphSurfaceSnapshot> {
  if (loading.state !== "Loading" || loading.query.scope !== "global") return loading;
  let current = loading;
  let restartCount = 0;
  const requestedCursors = new Set<string>();

  for (let page = 0; page < pageLimit; page += 1) {
    const requestedCursor = current.query.globalCursor;
    if (requestedCursor) {
      if (requestedCursors.has(requestedCursor)) {
        return applyDesktopGlobalGraphFailure(
          current,
          current.generation,
          "GLOBAL_GRAPH_CURSOR_STALLED",
          false,
        );
      }
      requestedCursors.add(requestedCursor);
    }

    const result = await loadDesktopGlobalKnowledgeGraph(client, current, projectionLimit);
    if (result.state === "Failed"
      && (result.errorCode === "SNAPSHOT_CHANGED"
        || result.errorCode === "GLOBAL_GRAPH_SNAPSHOT_CHANGED")
      && restartCount === 0) {
      restartCount += 1;
      requestedCursors.clear();
      current = restartDesktopGlobalGraphLoad(result);
      continue;
    }
    if (result.state === "Failed") return result;
    if (result.graph?.complete === true) return result;
    const nextCursor = result.graph?.nextCursor;
    if (!nextCursor) {
      return applyDesktopGlobalGraphFailure(
        result,
        result.generation,
        "GLOBAL_GRAPH_INCOMPLETE",
        false,
      );
    }
    current = requestDesktopGraphLoad(result, { globalCursor: nextCursor });
  }

  return applyDesktopGlobalGraphFailure(
    current,
    current.generation,
    "GLOBAL_GRAPH_PAGE_LIMIT_EXCEEDED",
    false,
  );
}

function restartDesktopGlobalGraphLoad(
  snapshot: DesktopGraphSurfaceSnapshot,
): DesktopGraphSurfaceSnapshot {
  return Object.freeze({
    ...snapshot,
    state: "Loading",
    generation: snapshot.generation + 1,
    query: Object.freeze({ ...snapshot.query, globalCursor: undefined }),
    graph: undefined,
    selectedNodeId: undefined,
    errorCode: undefined,
    retryable: undefined,
  });
}

function mergeGlobalGraphPage(
  current: DesktopGraphView | undefined,
  page: DesktopGlobalGraphView,
): DesktopGraphView | "conflict" | "limit_exceeded" | "snapshot_changed" {
  if (current?.sourceRevision !== undefined && current.sourceRevision !== page.sourceRevision) {
    return "snapshot_changed";
  }
  const nodes = new Map(current?.nodes.map((node) => [node.id, node]) ?? []);
  for (const node of page.nodes) {
    const existing = nodes.get(node.id);
    if (existing && !sameFlatRecord(existing, node)) return "conflict";
    nodes.set(node.id, node);
  }
  const edges = new Map(current?.edges.map((edge) => [edge.id, edge]) ?? []);
  for (const edge of page.edges) {
    const existing = edges.get(edge.id);
    if (existing && !sameFlatRecord(existing, edge)) return "conflict";
    edges.set(edge.id, edge);
  }
  if (
    nodes.size > GLOBAL_GRAPH_PAGE_POLICY.sessionNodeLimit
    || edges.size > GLOBAL_GRAPH_PAGE_POLICY.sessionEdgeLimit
  ) {
    return "limit_exceeded";
  }
  const nodeIds = new Set(nodes.keys());
  if ([...edges.values()].some((edge) => !nodeIds.has(edge.sourceId) || !nodeIds.has(edge.targetId))) {
    return "conflict";
  }
  return Object.freeze({
    status: current?.status === "degraded" || page.status === "degraded" ? "degraded" : "clean",
    nodes: Object.freeze([...nodes.values()]),
    edges: Object.freeze([...edges.values()]),
    candidateCount: nodes.size,
    filteredCount: (current?.filteredCount ?? 0) + page.filteredCount,
    sourceRevision: page.sourceRevision,
    complete: page.complete,
    nextCursor: page.nextCursor,
  });
}

function sameFlatRecord(
  left: object,
  right: object,
): boolean {
  const leftRecord = left as Readonly<Record<string, unknown>>;
  const rightRecord = right as Readonly<Record<string, unknown>>;
  const leftKeys = Object.keys(left).sort();
  const rightKeys = Object.keys(right).sort();
  return leftKeys.length === rightKeys.length
    && leftKeys.every((key, index) =>
      key === rightKeys[index] && sameFlatValue(leftRecord[key], rightRecord[key])
    );
}

function sameFlatValue(left: unknown, right: unknown): boolean {
  if (!Array.isArray(left) || !Array.isArray(right)) return left === right;
  return left.length === right.length
    && left.every((value, index) => value === right[index]);
}

export async function loadDesktopKnowledgeGraphWithFreshness(
  graphClient: Pick<LocalDesktopCommandClient, "getKnowledgeGraph">,
  projectionClient: Pick<DesktopProjectionTransport, "getFreshness">,
  loading: DesktopGraphSurfaceSnapshot,
): Promise<DesktopGraphSurfaceSnapshot> {
  const graphResult = await loadDesktopKnowledgeGraph(graphClient, loading);
  if (graphResult.state === "Failed" || !loading.query.centerDocumentId) return graphResult;
  try {
    const freshness = await projectionClient.getFreshness(loading.workspaceId, loading.query.centerDocumentId);
    return applyDesktopProjectionFreshness(graphResult, loading.generation, freshness);
  } catch (error) {
    const mapped = safeProjectionError(error);
    return applyDesktopGraphFailure(graphResult, loading.generation, mapped.code, mapped.retryable);
  }
}

export function applyDesktopGraphResult(
  snapshot: DesktopGraphSurfaceSnapshot,
  generation: number,
  graph: DesktopGraphView,
): DesktopGraphSurfaceSnapshot {
  if (generation !== snapshot.generation) return snapshot;
  const state = graph.nodes.length === 0
    ? "Empty"
    : graph.status === "clean"
      ? "Ready"
      : "Stale";
  return Object.freeze({
    ...snapshot,
    state,
    graph,
    globalLoadState: applyGlobalPageLoaded(snapshot, graph),
    selectedNodeId: graph.nodes.some((node) => node.id === snapshot.selectedNodeId)
      ? snapshot.selectedNodeId
      : graph.centerDocumentId ?? graph.nodes[0]?.id,
    errorCode: undefined,
    retryable: undefined,
  });
}

function applyGlobalPageLoaded(
  snapshot: DesktopGraphSurfaceSnapshot,
  graph: DesktopGraphView,
): GraphLoadState | undefined {
  if (snapshot.query.scope !== "global") return snapshot.globalLoadState;
  const current = snapshot.globalLoadState ?? transitionGraphLoadState(
    createGraphLoadState(),
    { type: "LoadRequested" },
  ).state;
  return transitionGraphLoadState(current, {
    type: "PageLoaded",
    generation: current.generation,
    complete: graph.complete === true,
  }).state;
}

export type DesktopGraphView = Pick<KnowledgeGraphView, "status" | "nodes" | "edges"> & {
  readonly centerDocumentId?: string;
  readonly stats?: KnowledgeGraphView["stats"];
  readonly freshnessRevision?: string;
  readonly candidateCount?: number;
  readonly filteredCount?: number;
  readonly sourceRevision?: string;
  readonly complete?: boolean;
  readonly nextCursor?: string;
};

function applyDesktopGlobalGraphFailure(
  snapshot: DesktopGraphSurfaceSnapshot,
  generation: number,
  errorCode: string,
  retryable: boolean,
): DesktopGraphSurfaceSnapshot {
  if (generation !== snapshot.generation) return snapshot;
  const globalLoadState = applyGlobalLoadFailure(snapshot, errorCode, retryable);
  return Object.freeze({
    ...snapshot,
    state: "Failed",
    errorCode,
    retryable,
    globalLoadState,
  });
}

function applyGlobalLoadFailure(
  snapshot: DesktopGraphSurfaceSnapshot,
  errorCode: string,
  retryable: boolean,
): GraphLoadState {
  const current = snapshot.globalLoadState ?? transitionGraphLoadState(
    createGraphLoadState(),
    { type: "LoadRequested" },
  ).state;
  if (errorCode.includes("SNAPSHOT_CHANGED")) {
    return transitionGraphLoadState(current, {
      type: "SnapshotChanged",
      generation: current.generation,
    }).state;
  }
  if (
    errorCode.includes("CAPACITY_EXCEEDED")
    || errorCode.includes("SESSION_LIMIT_EXCEEDED")
    || errorCode.includes("PAGE_LIMIT_EXCEEDED")
  ) {
    return transitionGraphLoadState(current, {
      type: "CapacityExceeded",
      generation: current.generation,
    }).state;
  }
  return transitionGraphLoadState(current, {
    type: "LoadFailed",
    generation: current.generation,
    errorCode,
    retryable,
  }).state;
}

export function applyDesktopGraphFailure(
  snapshot: DesktopGraphSurfaceSnapshot,
  generation: number,
  errorCode: string,
  retryable: boolean,
): DesktopGraphSurfaceSnapshot {
  if (generation !== snapshot.generation) return snapshot;
  return Object.freeze({
    ...snapshot,
    state: errorCode === "GRAPH_PROJECTION_NOT_FOUND" ? "Empty" : "Failed",
    graph: undefined,
    selectedNodeId: undefined,
    errorCode,
    retryable,
  });
}

export function applyDesktopProjectionFreshness(
  snapshot: DesktopGraphSurfaceSnapshot,
  generation: number,
  freshness: DesktopProjectionFreshnessView,
): DesktopGraphSurfaceSnapshot {
  if (generation !== snapshot.generation) return snapshot;
  const state = freshness.state === "ready"
    ? snapshot.graph?.nodes.length === 0 ? "Empty" : "Ready"
    : freshness.state === "stale" ? "Stale"
      : freshness.state === "repairing" ? "Repairing" : "Failed";
  return Object.freeze({
    ...snapshot,
    state,
    freshness,
    errorCode: state === "Failed" ? "PROJECTION_REPAIR_FAILED" : undefined,
    retryable: state === "Failed" ? true : undefined,
  });
}

export interface OptimisticCurrentDocumentLinksInput {
  readonly workspaceId: string;
  readonly documentId: string;
  readonly title?: string;
  readonly body: string;
}

export function applyOptimisticCurrentDocumentLinks(
  snapshot: DesktopGraphSurfaceSnapshot,
  input: OptimisticCurrentDocumentLinksInput,
): DesktopGraphSurfaceSnapshot {
  const workspaceId = input.workspaceId.trim();
  const documentId = input.documentId.trim();
  if (!workspaceId || !documentId || workspaceId !== snapshot.workspaceId) return snapshot;
  if (snapshot.query.scope === "local" && snapshot.query.centerDocumentId && snapshot.query.centerDocumentId !== documentId) {
    return snapshot;
  }

  const existingGraph = snapshot.graph;
  const existingNodes = existingGraph?.nodes ?? [];
  const existingEdges = existingGraph?.edges ?? [];
  const nextNodes = new Map(existingNodes.map((node) => [node.id, node]));
  if (!nextNodes.has(documentId)) {
    nextNodes.set(documentId, Object.freeze({
      id: documentId,
      kind: "document",
      ...(input.title?.trim() ? { label: input.title.trim() } : {}),
      availability: "available",
      canNavigate: true,
    }));
  }

  const outgoingTargets = findWikilinkDecorations(input.body)
    .map((decoration) => decoration.target.trim())
    .filter((target, index, targets) => target.length > 0 && targets.indexOf(target) === index);
  const optimisticTargetIds = new Set<string>();
  const nextEdges: KnowledgeGraphEdgeView[] = existingEdges
    .filter((edge) => edge.kind !== "document_link" || edge.sourceId !== documentId)
    .filter((edge) => !edge.id.startsWith("optimistic-document-link:"));

  for (const target of outgoingTargets) {
    const targetNode = resolveOptimisticTargetNode(nextNodes, target);
    nextNodes.set(targetNode.id, targetNode);
    optimisticTargetIds.add(targetNode.id);
    nextEdges.push(Object.freeze({
      id: `optimistic-document-link:${documentId}:${targetNode.id}`,
      sourceId: documentId,
      targetId: targetNode.id,
      kind: "document_link",
    }));
  }

  const referencedNodeIds = new Set<string>([documentId]);
  for (const edge of nextEdges) {
    referencedNodeIds.add(edge.sourceId);
    referencedNodeIds.add(edge.targetId);
  }
  const nodes = [...nextNodes.values()].filter((node) => {
    if (!node.id.startsWith("optimistic-unresolved:")) return true;
    return optimisticTargetIds.has(node.id) || referencedNodeIds.has(node.id);
  });
  const graph: DesktopGraphView = Object.freeze({
    centerDocumentId: existingGraph?.centerDocumentId ?? snapshot.query.centerDocumentId ?? documentId,
    status: "clean",
    nodes: Object.freeze(nodes),
    edges: Object.freeze(nextEdges),
    stats: Object.freeze({
      candidateCount: nodes.length,
      filteredCount: 0,
    }),
    freshnessRevision: existingGraph?.freshnessRevision ?? "optimistic-current-edit",
    candidateCount: existingGraph?.candidateCount,
    sourceRevision: existingGraph?.sourceRevision,
    complete: existingGraph?.complete,
    nextCursor: existingGraph?.nextCursor,
  });

  return Object.freeze({
    ...snapshot,
    state: graph.nodes.length === 0 ? "Empty" : "Ready",
    generation: snapshot.generation + 1,
    graph,
    selectedNodeId: graph.nodes.some((node) => node.id === snapshot.selectedNodeId)
      ? snapshot.selectedNodeId
      : documentId,
    errorCode: undefined,
    retryable: undefined,
  });
}

function resolveOptimisticTargetNode(
  nodes: ReadonlyMap<string, KnowledgeGraphNodeView>,
  target: string,
): KnowledgeGraphNodeView {
  const existing = [...nodes.values()].find((node) => {
    if (node.kind !== "document") return false;
    return node.id === target || node.label === target;
  });
  if (existing) return existing;
  return Object.freeze({
    id: `optimistic-unresolved:${encodeURIComponent(target)}`,
    kind: "unresolved_link",
    label: target,
    availability: "missing",
    canNavigate: false,
  });
}

export function requestDesktopGraphRepair(
  snapshot: DesktopGraphSurfaceSnapshot,
): DesktopGraphSurfaceSnapshot {
  if (snapshot.query.scope === "global" || !snapshot.query.centerDocumentId) return snapshot;
  return Object.freeze({
    ...snapshot,
    state: "Repairing",
    generation: snapshot.generation + 1,
    errorCode: undefined,
    retryable: undefined,
  });
}

export async function repairDesktopKnowledgeGraph(
  projectionClient: Pick<DesktopProjectionTransport, "startRepair" | "runRepair" | "getRepairStatus" | "getFreshness">,
  graphClient: Pick<LocalDesktopCommandClient, "getKnowledgeGraph">,
  repairing: DesktopGraphSurfaceSnapshot,
): Promise<DesktopGraphSurfaceSnapshot> {
  const documentId = repairing.query.centerDocumentId;
  if (repairing.state !== "Repairing" || !documentId) return repairing;
  try {
    const started = await projectionClient.startRepair(repairing.workspaceId, documentId);
    await projectionClient.runRepair(repairing.workspaceId, started.operationId);
    const status = await projectionClient.getRepairStatus(repairing.workspaceId, started.operationId);
    if (status.state !== "succeeded") {
      return status.state === "queued" || status.state === "running" || status.state === "publishing" || status.state === "cancel_pending"
        ? Object.freeze({ ...repairing, freshness: undefined })
        : applyDesktopGraphFailure(repairing, repairing.generation, `projection_repair.${status.state}`, status.state === "failed_retryable");
    }
    const freshness = await projectionClient.getFreshness(repairing.workspaceId, documentId);
    const graph = await graphClient.getKnowledgeGraph(createKnowledgeGraphQuery(
      repairing.workspaceId,
      documentId,
      repairing.query,
    ));
    return applyDesktopProjectionFreshness(
      applyDesktopGraphResult(repairing, repairing.generation, graph),
      repairing.generation,
      freshness,
    );
  } catch (error) {
    const mapped = safeProjectionError(error);
    return applyDesktopGraphFailure(repairing, repairing.generation, mapped.code, mapped.retryable);
  }
}

export function selectDesktopGraphNode(
  snapshot: DesktopGraphSurfaceSnapshot,
  nodeId: string,
): DesktopGraphSurfaceSnapshot {
  if (!snapshot.graph?.nodes.some((node) => node.id === nodeId)) return snapshot;
  return Object.freeze({ ...snapshot, selectedNodeId: nodeId });
}

function safeProjectionError(error: unknown): { readonly code: string; readonly retryable: boolean } {
  if (typeof error === "object" && error !== null
    && "code" in error && typeof error.code === "string"
    && "retryable" in error && typeof error.retryable === "boolean") {
    return { code: error.code, retryable: error.retryable };
  }
  return { code: "COMMAND_BRIDGE_FAILED", retryable: false };
}
