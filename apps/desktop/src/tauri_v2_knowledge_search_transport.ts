import type { TauriInvoke } from "./tauri_home_transport.ts";

export interface DesktopV2KnowledgeSearchRequest {
  readonly query: string;
  readonly sources: readonly ("document" | "asset_metadata")[];
  readonly limit: number;
  readonly cursor?: string;
}

export interface DesktopV2KnowledgeSearchPage {
  readonly items: readonly DesktopV2KnowledgeSearchItem[];
  readonly sourceRevision: string;
  readonly nextCursor?: string;
}

export interface DesktopV2KnowledgeSearchItem {
  readonly resource: string;
  readonly title: string;
  readonly snippet: string;
  readonly citation: string;
  readonly source: "document" | "asset_metadata";
  readonly sourceRevision: string;
}

export async function searchDesktopV2Knowledge(
  invoke: TauriInvoke,
  request: DesktopV2KnowledgeSearchRequest,
): Promise<DesktopV2KnowledgeSearchPage | undefined> {
  if (!isRequest(request)) return undefined;
  try {
    const response = await invoke("search_desktop_v2_knowledge", {
      request: {
        query: request.query,
        sources: [...request.sources],
        limit: request.limit,
        cursor: request.cursor,
      },
    });
    return isResponse(response) ? response.data : undefined;
  } catch {
    return undefined;
  }
}

export interface DesktopV2KnowledgeCurrent { readonly resource: string; readonly title: string; readonly markdown: string; readonly sourceRevision: string; }
export interface DesktopV2KnowledgeRelatedItem { readonly resource: string; readonly title: string; readonly relationKind: "outgoing_link" | "incoming_link"; }
export interface DesktopV2KnowledgeRelatedPage { readonly items: readonly DesktopV2KnowledgeRelatedItem[]; readonly sourceRevision: string; }

export async function readDesktopV2Knowledge(invoke: TauriInvoke, resource: string): Promise<DesktopV2KnowledgeCurrent | undefined> {
  if (!isOpaque(resource, "resource:v1:")) return undefined;
  try { const response = await invoke("read_desktop_v2_knowledge", { request: { resource } }); return isCurrentResponse(response) ? response.data : undefined; } catch { return undefined; }
}

export async function listDesktopV2KnowledgeRelated(invoke: TauriInvoke, resource: string, limit: number): Promise<DesktopV2KnowledgeRelatedPage | undefined> {
  if (!isOpaque(resource, "resource:v1:") || !Number.isInteger(limit) || limit < 1 || limit > 100) return undefined;
  try { const response = await invoke("list_desktop_v2_knowledge_related", { request: { resource, limit } }); return isRelatedResponse(response) ? response.data : undefined; } catch { return undefined; }
}

function isRequest(value: DesktopV2KnowledgeSearchRequest): boolean {
  return value.query.trim().length > 0
    && value.limit >= 1 && value.limit <= 100 && Number.isInteger(value.limit)
    && value.sources.length > 0
    && value.sources.every((source) => source === "document" || source === "asset_metadata")
    && (value.cursor === undefined || isOpaque(value.cursor, "search:v1:"));
}

function isResponse(value: unknown): value is { readonly ok: true; readonly data: DesktopV2KnowledgeSearchPage } {
  if (!isRecord(value) || value.ok !== true || !isRecord(value.data)) return false;
  const data = value.data;
  return isOpaque(data.sourceRevision, "source-revision:v1:")
    && (data.nextCursor === null || data.nextCursor === undefined || isOpaque(data.nextCursor, "search:v1:"))
    && Array.isArray(data.items)
    && data.items.every(isItem)
    && !Object.prototype.hasOwnProperty.call(data, "workspaceId")
    && !Object.prototype.hasOwnProperty.call(data, "documentId")
    && !Object.prototype.hasOwnProperty.call(data, "path");
}

function isItem(value: unknown): value is DesktopV2KnowledgeSearchItem {
  return isRecord(value)
    && isOpaque(value.resource, "resource:v1:")
    && isText(value.title) && isText(value.snippet)
    && isOpaque(value.citation, "citation:v1:")
    && (value.source === "document" || value.source === "asset_metadata")
    && isOpaque(value.sourceRevision, "source-revision:v1:")
    && !Object.prototype.hasOwnProperty.call(value, "documentId")
    && !Object.prototype.hasOwnProperty.call(value, "path")
    && !Object.prototype.hasOwnProperty.call(value, "workspaceId");
}
function isCurrentResponse(value: unknown): value is { readonly ok: true; readonly data: DesktopV2KnowledgeCurrent } {
  if (!isRecord(value) || value.ok !== true || !isRecord(value.data)) return false;
  const data = value.data;
  return isOpaque(data.resource, "resource:v1:") && isText(data.title) && typeof data.markdown === "string" && isOpaque(data.sourceRevision, "source-revision:v1:") && hasNoLocator(data);
}
function isRelatedResponse(value: unknown): value is { readonly ok: true; readonly data: DesktopV2KnowledgeRelatedPage } {
  if (!isRecord(value) || value.ok !== true || !isRecord(value.data)) return false;
  const data = value.data;
  return isOpaque(data.sourceRevision, "source-revision:v1:") && Array.isArray(data.items) && data.items.every((item) => isRecord(item) && isOpaque(item.resource, "resource:v1:") && isText(item.title) && (item.relationKind === "outgoing_link" || item.relationKind === "incoming_link") && hasNoLocator(item)) && hasNoLocator(data);
}
function hasNoLocator(value: Record<string, unknown>): boolean { return !["workspaceId", "documentId", "path", "versionId", "storagePath"].some((key) => Object.prototype.hasOwnProperty.call(value, key)); }

function isOpaque(value: unknown, prefix: string): value is string {
  return typeof value === "string" && value.startsWith(prefix) && /^[A-Za-z0-9_-]+$/.test(value.slice(prefix.length));
}
function isText(value: unknown): value is string { return typeof value === "string" && value.trim().length > 0; }
function isRecord(value: unknown): value is Record<string, unknown> { return typeof value === "object" && value !== null && !Array.isArray(value); }
