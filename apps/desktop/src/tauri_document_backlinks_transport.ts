import { LocalDesktopCommandClientError, type LinkOverviewQuery, type LinkOverviewView } from "@sponzey-cabinet/client-core";
import type { TauriInvoke } from "./tauri_home_transport.ts";

export type DesktopDocumentBacklinks = Pick<LinkOverviewView, "queryName" | "workspaceId" | "documentId" | "backlinks"> & { readonly nextCursor?: string };
export interface DesktopDocumentBacklinksClient {
  getLinkOverview(query: LinkOverviewQuery & { readonly cursor?: string }): Promise<DesktopDocumentBacklinks>;
}

export function createTauriDocumentBacklinksClient(invoke: TauriInvoke): DesktopDocumentBacklinksClient {
  return {
    async getLinkOverview(query) {
      if (query.queryName !== "get-link-overview" || !nonempty(query.workspaceId) || !nonempty(query.documentId)
        || (query.cursor !== undefined && !cursor(query.cursor))) throw bridgeFailure();
      try {
        const response = await invoke("get_desktop_document_backlinks", {
          request: { workspaceId: query.workspaceId, documentId: query.documentId, cursor: query.cursor ?? null, limit: 50 },
        });
        if (!record(response)) throw bridgeFailure();
        if (response.ok === false) {
          const codes = ["LINK_OVERVIEW_INVALID_INPUT", "LINK_OVERVIEW_DOCUMENT_NOT_FOUND", "LINK_OVERVIEW_PROJECTION_UNAVAILABLE"] as const;
          const code = codes.find(candidate => candidate === response.errorCode);
          if (code && typeof response.retryable === "boolean") {
            throw new LocalDesktopCommandClientError(code, response.retryable);
          }
          throw bridgeFailure();
        }
        if (response.ok !== true || !isBacklinks(response.data, query)) throw bridgeFailure();
        return response.data;
      } catch (error) {
        if (error instanceof LocalDesktopCommandClientError) throw error;
        throw bridgeFailure();
      }
    },
  };
}

function isBacklinks(value: unknown, query: LinkOverviewQuery): value is DesktopDocumentBacklinks {
  if (!record(value) || !onlyKeys(value, ["queryName", "workspaceId", "documentId", "backlinks", "nextCursor"])
    || value.queryName !== query.queryName || value.workspaceId !== query.workspaceId || value.documentId !== query.documentId
    || (value.nextCursor !== undefined && !cursor(value.nextCursor)) || !Array.isArray(value.backlinks) || value.backlinks.length > 50) return false;
  const seen = new Set<string>();
  return value.backlinks.every(item => {
    if (!record(item) || !onlyKeys(item, ["workspaceId", "sourceDocumentId", "targetDocumentId", "sourceTitle", "sourcePath"])
      || item.workspaceId !== query.workspaceId || item.targetDocumentId !== query.documentId
      || !nonempty(item.sourceDocumentId) || !nonempty(item.sourceTitle) || typeof item.sourcePath !== "string" || seen.has(item.sourceDocumentId)) return false;
    seen.add(item.sourceDocumentId);
    return true;
  });
}
function onlyKeys(value: Record<string, unknown>, keys: readonly string[]): boolean { return Object.keys(value).every(key => keys.includes(key)); }
function nonempty(value: unknown): value is string { return typeof value === "string" && value.trim().length > 0; }
function cursor(value: unknown): value is string { return typeof value === "string" && /^[0-9]{1,16}$/.test(value); }
function record(value: unknown): value is Record<string, unknown> { return typeof value === "object" && value !== null && !Array.isArray(value); }
function bridgeFailure(): LocalDesktopCommandClientError { return new LocalDesktopCommandClientError("COMMAND_BRIDGE_FAILED", false); }
