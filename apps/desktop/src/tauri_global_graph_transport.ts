import type { TauriInvoke } from "./tauri_home_transport.ts";
import { isOptionalGraphCreationTime } from "./graph_node_metadata_contract.ts";
import { isSafeGraphTagList } from "./graph_tag_contract.ts";

const MAX_CONTINUATION_LENGTH = 16_384;

export interface DesktopGlobalGraphQuery {
  readonly workspaceId: string;
  readonly cursor?: string;
  readonly includeUnresolved: boolean;
  readonly includeAssets: boolean;
  readonly showOrphans: boolean;
  readonly existingDocumentsOnly: boolean;
  readonly projectionLimit: number;
  readonly nodeLimit: number;
  readonly edgeLimit: number;
}

export interface DesktopGlobalGraphView {
  readonly status: "clean" | "degraded";
  readonly nodes: readonly {
    readonly id: string;
    readonly kind: "document" | "unresolved_link" | "attachment" | "external_link";
    readonly label: string;
    readonly breadcrumbLabel: string;
    readonly availability: "available" | "missing";
    readonly canNavigate: boolean;
    readonly tags: readonly string[];
    readonly createdAtEpochMs?: number;
  }[];
  readonly edges: readonly {
    readonly id: string;
    readonly sourceId: string;
    readonly targetId: string;
    readonly kind: "document_link" | "attachment_reference" | "external_reference" | "canvas_relation";
  }[];
  readonly candidateCount: number;
  readonly filteredCount: number;
  readonly sourceRevision: string;
  readonly complete: boolean;
  readonly nextCursor?: string;
}

export interface DesktopGlobalGraphClient {
  getGlobalGraph(query: DesktopGlobalGraphQuery): Promise<DesktopGlobalGraphView>;
}

export class DesktopGlobalGraphTransportError extends Error {
  readonly code: string;
  readonly retryable: boolean;

  constructor(code: string, retryable: boolean) {
    super(code);
    this.name = "DesktopGlobalGraphTransportError";
    this.code = code;
    this.retryable = retryable;
  }
}

export function createTauriGlobalGraphTransport(invoke: TauriInvoke): DesktopGlobalGraphClient {
  return Object.freeze({
    async getGlobalGraph(query) {
      let response: unknown;
      const request = {
        workspaceId: query.workspaceId,
        ...(query.cursor ? { cursor: query.cursor } : {}),
        includeUnresolved: query.includeUnresolved,
        includeAssets: query.includeAssets,
        showOrphans: query.showOrphans,
        existingDocumentsOnly: query.existingDocumentsOnly,
        projectionLimit: query.projectionLimit,
        nodeLimit: query.nodeLimit,
        edgeLimit: query.edgeLimit,
      };
      try {
        response = await invoke("get_desktop_global_knowledge_graph", { request });
      } catch {
        throw new DesktopGlobalGraphTransportError("COMMAND_BRIDGE_FAILED", false);
      }
      if (!isResponse(response)) {
        if (isRecord(response) && response.ok === false
          && typeof response.errorCode === "string"
          && typeof response.retryable === "boolean") {
          throw new DesktopGlobalGraphTransportError(response.errorCode, response.retryable);
        }
        throw new DesktopGlobalGraphTransportError("COMMAND_BRIDGE_FAILED", false);
      }
      return Object.freeze({
        ...response.data,
        nextCursor: typeof response.data.nextCursor === "string"
          ? response.data.nextCursor
          : undefined,
      });
    },
  });
}

function isResponse(
  value: unknown,
): value is { ok: true; data: DesktopGlobalGraphView & { nextCursor?: string | null } } {
  if (!isRecord(value) || value.ok !== true || !isRecord(value.data)) return false;
  const data = value.data;
  const cursor = data.nextCursor;
  const hasCursor = typeof cursor === "string" && cursor.length > 0
    && cursor.length <= MAX_CONTINUATION_LENGTH;
  return (data.status === "clean" || data.status === "degraded")
    && Array.isArray(data.nodes)
    && data.nodes.every(isGraphNode)
    && Array.isArray(data.edges)
    && data.edges.every(isGraphEdge)
    && Number.isSafeInteger(data.candidateCount)
    && Number(data.candidateCount) >= 0
    && Number.isSafeInteger(data.filteredCount)
    && Number(data.filteredCount) >= 0
    && typeof data.sourceRevision === "string"
    && /^[a-f0-9]{64}$/.test(data.sourceRevision)
    && typeof data.complete === "boolean"
    && (data.complete ? cursor === undefined || cursor === null : hasCursor);
}

function isGraphNode(value: unknown): boolean {
  return isRecord(value)
    && typeof value.id === "string"
    && typeof value.kind === "string"
    && typeof value.label === "string"
    && typeof value.breadcrumbLabel === "string"
    && (value.availability === "available" || value.availability === "missing")
    && typeof value.canNavigate === "boolean"
    && isSafeGraphTagList(value.tags)
    && isOptionalGraphCreationTime(value.createdAtEpochMs);
}

function isGraphEdge(value: unknown): boolean {
  return isRecord(value)
    && typeof value.id === "string"
    && typeof value.sourceId === "string"
    && typeof value.targetId === "string"
    && typeof value.kind === "string";
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
