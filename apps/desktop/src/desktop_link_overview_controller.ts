import {
  LocalDesktopCommandClientError,
  createLinkOverviewQuery,
} from "@sponzey-cabinet/client-core";
import {
  type LinkPanelViewModel,
} from "@sponzey-cabinet/ui";
import type { DesktopDocumentBacklinksClient } from "./tauri_document_backlinks_transport.ts";

export type DesktopLinkOverviewState = "Idle" | "Loading" | "Ready" | "Empty" | "Failed";

export interface DesktopLinkOverviewSnapshot {
  readonly state: DesktopLinkOverviewState;
  readonly workspaceId: string;
  readonly documentId: string;
  readonly generation: number;
  readonly panel?: Pick<LinkPanelViewModel, "backlinks">;
  readonly nextCursor?: string;
  readonly errorCode?: string;
  readonly retryable?: boolean;
}

export function createDesktopLinkOverviewSnapshot(
  workspaceId: string,
  documentId: string,
): DesktopLinkOverviewSnapshot {
  return Object.freeze({ state: "Idle", workspaceId, documentId, generation: 0 });
}

export function requestDesktopLinkOverviewLoad(
  snapshot: DesktopLinkOverviewSnapshot,
): DesktopLinkOverviewSnapshot {
  return Object.freeze({
    ...snapshot,
    state: "Loading",
    generation: snapshot.generation + 1,
    panel: undefined,
    errorCode: undefined,
    retryable: undefined,
    nextCursor: undefined,
  });
}

export async function loadDesktopLinkOverview(
  client: DesktopDocumentBacklinksClient,
  loading: DesktopLinkOverviewSnapshot,
): Promise<DesktopLinkOverviewSnapshot> {
  if (loading.state !== "Loading") return loading;
  try {
    const overview = await client.getLinkOverview(
      { ...createLinkOverviewQuery(loading.workspaceId, loading.documentId), ...(loading.panel ? { cursor: loading.nextCursor } : {}) },
    );
    if (overview.nextCursor && overview.nextCursor === loading.nextCursor) throw new LocalDesktopCommandClientError("COMMAND_BRIDGE_FAILED", false);
    const merged = new Map((loading.panel?.backlinks ?? []).map(item => [item.sourceDocumentId, item]));
    for (const item of overview.backlinks) merged.set(item.sourceDocumentId, item);
    const panel = { backlinks: [...merged.values()] };
    const itemCount = panel.backlinks.length;
    return Object.freeze({
      ...loading,
      state: itemCount === 0 && !overview.nextCursor ? "Empty" : "Ready",
      panel,
      nextCursor: overview.nextCursor,
      errorCode: undefined,
      retryable: undefined,
    });
  } catch (error) {
    const mapped = error instanceof LocalDesktopCommandClientError
      ? { code: error.code, retryable: error.retryable }
      : { code: "COMMAND_BRIDGE_FAILED", retryable: false };
    return Object.freeze({
      ...loading,
      state: "Failed",
      panel: loading.panel,
      errorCode: mapped.code,
      retryable: mapped.retryable,
    });
  }
}

export function requestDesktopLinkOverviewNextPage(snapshot: DesktopLinkOverviewSnapshot): DesktopLinkOverviewSnapshot {
  if (!snapshot.nextCursor || snapshot.state === "Loading") return snapshot;
  return Object.freeze({ ...snapshot, state: "Loading", generation: snapshot.generation + 1, errorCode: undefined, retryable: undefined });
}
