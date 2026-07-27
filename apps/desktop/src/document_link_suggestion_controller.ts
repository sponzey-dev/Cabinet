import type {
  DocumentNavigatorQuery,
  DocumentNavigatorResult,
  LocalDesktopCommandClient,
} from "@sponzey-cabinet/client-core";

import {
  rankDocumentLinkSuggestions,
  type DocumentLinkSuggestion,
  type DocumentLinkSuggestionSource,
} from "./wikilink_suggestion_contract.ts";

export interface DocumentLinkSuggestionQuery {
  readonly workspaceHandle: string;
  readonly currentDocumentHandle: string;
  readonly normalizedQuery: string;
  readonly limit: number;
  readonly requestGeneration: number;
}

export type DocumentLinkSuggestionCompleteness =
  | "CompleteMatchSet"
  | "BoundedMatchSet";

export interface DocumentLinkSuggestionResult {
  readonly requestGeneration: number;
  readonly completeness: DocumentLinkSuggestionCompleteness;
  readonly candidates: readonly DocumentLinkSuggestion[];
}

export interface DocumentLinkSuggestionProvider {
  readonly search: (
    query: DocumentLinkSuggestionQuery,
  ) => Promise<DocumentLinkSuggestionResult>;
  readonly subscribeInvalidation?: (listener: () => void) => () => void;
}

export interface IndexedDocumentLinkSuggestionProvider
  extends DocumentLinkSuggestionProvider {
  readonly subscribeInvalidation: (listener: () => void) => () => void;
  readonly invalidate: () => void;
}

export class DocumentLinkSuggestionProviderError extends Error {
  readonly code:
    | "DOCUMENT_LINK_SUGGESTION_INVALID_QUERY"
    | "DOCUMENT_LINK_SUGGESTION_UNAVAILABLE";

  constructor(code: DocumentLinkSuggestionProviderError["code"]) {
    super(`document link suggestion provider failed: ${code}`);
    this.name = "DocumentLinkSuggestionProviderError";
    this.code = code;
  }
}

export interface DocumentLinkSuggestionContext {
  readonly workspaceHandle: string;
  readonly documentHandle: string;
  readonly from: number;
  readonly to: number;
  readonly normalizedQuery: string;
}

export type DocumentLinkSuggestionStatus =
  | "Closed"
  | "AwaitingQuery"
  | "Loading"
  | "Ready"
  | "Empty"
  | "Failed";

export interface DocumentLinkSuggestionSnapshot {
  readonly status: DocumentLinkSuggestionStatus;
  readonly requestGeneration: number;
  readonly context?: DocumentLinkSuggestionContext;
  readonly candidates: readonly DocumentLinkSuggestion[];
  readonly selectedIndex?: number;
  readonly completeness?: DocumentLinkSuggestionCompleteness;
  readonly errorCode?: string;
}

export type DocumentLinkSuggestionEvent =
  | { readonly type: "TriggerDetected"; readonly context: DocumentLinkSuggestionContext }
  | { readonly type: "QueryChanged"; readonly context: DocumentLinkSuggestionContext }
  | { readonly type: "CompositionStarted" }
  | { readonly type: "CompositionEnded"; readonly context: DocumentLinkSuggestionContext }
  | {
      readonly type: "SelectionMoved";
      readonly movement: "Next" | "Previous" | "First" | "Last";
    }
  | { readonly type: "SelectionSelected"; readonly index: number }
  | { readonly type: "CandidateCommitted" }
  | { readonly type: "Dismissed" }
  | { readonly type: "CaretLeftRange" }
  | { readonly type: "DocumentChanged" }
  | { readonly type: "CatalogInvalidated" }
  | { readonly type: "EditorDestroyed" };

export interface DocumentLinkSuggestionController {
  readonly snapshot: () => DocumentLinkSuggestionSnapshot;
  readonly dispatch: (event: DocumentLinkSuggestionEvent) => Promise<void>;
}

const CANDIDATE_LIMIT_MAX = 8;
const PROVIDER_FETCH_LIMIT = 64;

export function createIndexedDocumentLinkSuggestionProvider(
  client: Pick<LocalDesktopCommandClient, "getDocumentNavigator">,
): IndexedDocumentLinkSuggestionProvider {
  const invalidationListeners = new Set<() => void>();
  return Object.freeze({
    subscribeInvalidation(listener): () => void {
      invalidationListeners.add(listener);
      return () => {
        invalidationListeners.delete(listener);
      };
    },
    invalidate(): void {
      [...invalidationListeners].forEach((listener) => listener());
    },
    async search(query): Promise<DocumentLinkSuggestionResult> {
      validateProviderQuery(query);
      const navigatorQuery: DocumentNavigatorQuery = {
        workspaceId: query.workspaceHandle,
        view: "Tree",
        ...(query.normalizedQuery ? { filter: query.normalizedQuery } : {}),
        limit: PROVIDER_FETCH_LIMIT,
      };
      const result = await client.getDocumentNavigator(navigatorQuery);
      validateNavigatorResult(query, result);
      if (result.state === "Degraded") {
        throw new DocumentLinkSuggestionProviderError(
          "DOCUMENT_LINK_SUGGESTION_UNAVAILABLE",
        );
      }

      const sources = result.items
        .filter((item) => item.documentId !== query.currentDocumentHandle)
        .map<DocumentLinkSuggestionSource>((item) => ({
          documentHandle: item.documentId,
          title: item.title,
          contextLabel: groupBreadcrumb(item.collections),
        }));
      return Object.freeze({
        requestGeneration: query.requestGeneration,
        completeness: result.nextCursor
          ? "BoundedMatchSet"
          : "CompleteMatchSet",
        candidates: rankDocumentLinkSuggestions(
          sources,
          query.normalizedQuery,
          query.limit,
        ),
      });
    },
  });
}

export function createDocumentLinkSuggestionController(
  provider: DocumentLinkSuggestionProvider,
  onSnapshot?: (snapshot: DocumentLinkSuggestionSnapshot) => void,
): DocumentLinkSuggestionController {
  let current = closedSnapshot(0);
  const publish = (next: DocumentLinkSuggestionSnapshot): void => {
    current = next;
    onSnapshot?.(current);
  };

  const close = (): void => {
    publish(closedSnapshot(current.requestGeneration + 1));
  };

  const startQuery = async (
    context: DocumentLinkSuggestionContext,
  ): Promise<void> => {
    const requestGeneration = current.requestGeneration + 1;
    publish(Object.freeze({
      status: "Loading",
      requestGeneration,
      context: copyContext(context),
      candidates: Object.freeze([]),
    }));
    try {
      const result = await provider.search({
        workspaceHandle: context.workspaceHandle,
        currentDocumentHandle: context.documentHandle,
        normalizedQuery: context.normalizedQuery,
        limit: CANDIDATE_LIMIT_MAX,
        requestGeneration,
      });
      if (!isCurrentRequest(current, context, requestGeneration)) return;
      if (result.requestGeneration !== requestGeneration) return;
      const candidates = Object.freeze(result.candidates.slice(0, CANDIDATE_LIMIT_MAX));
      publish(Object.freeze({
        status: candidates.length > 0 ? "Ready" : "Empty",
        requestGeneration,
        context: copyContext(context),
        candidates,
        selectedIndex: firstSelectableIndex(candidates),
        completeness: result.completeness,
      }));
    } catch (error) {
      if (!isCurrentRequest(current, context, requestGeneration)) return;
      publish(Object.freeze({
        status: "Failed",
        requestGeneration,
        context: copyContext(context),
        candidates: Object.freeze([]),
        errorCode: error instanceof DocumentLinkSuggestionProviderError
          ? error.code
          : "DOCUMENT_LINK_SUGGESTION_FAILED",
      }));
    }
  };

  return Object.freeze({
    snapshot: () => current,
    async dispatch(event): Promise<void> {
      if (event.type === "CompositionStarted") {
        publish(Object.freeze({
          status: "AwaitingQuery",
          requestGeneration: current.requestGeneration + 1,
          context: current.context ? copyContext(current.context) : undefined,
          candidates: Object.freeze([]),
        }));
        return;
      }
      if (
        event.type === "TriggerDetected" ||
        event.type === "QueryChanged"
      ) {
        if (current.status === "AwaitingQuery") {
          publish(Object.freeze({
            ...current,
            context: copyContext(event.context),
          }));
          return;
        }
        await startQuery(event.context);
        return;
      }
      if (event.type === "CompositionEnded") {
        await startQuery(event.context);
        return;
      }
      if (event.type === "SelectionMoved") {
        publish(moveSelection(current, event.movement));
        return;
      }
      if (event.type === "SelectionSelected") {
        publish(selectCandidate(current, event.index));
        return;
      }
      if (event.type === "CatalogInvalidated") {
        if (
          current.status !== "Closed"
          && current.status !== "AwaitingQuery"
          && current.context
        ) {
          await startQuery(current.context);
        }
        return;
      }
      close();
    },
  });
}

function selectCandidate(
  snapshot: DocumentLinkSuggestionSnapshot,
  index: number,
): DocumentLinkSuggestionSnapshot {
  if (
    snapshot.status !== "Ready"
    || !Number.isInteger(index)
    || snapshot.candidates[index]?.availability !== "Selectable"
  ) {
    return snapshot;
  }
  return Object.freeze({ ...snapshot, selectedIndex: index });
}

function validateProviderQuery(query: DocumentLinkSuggestionQuery): void {
  if (
    !query.workspaceHandle.trim()
    || !query.currentDocumentHandle.trim()
    || !Number.isInteger(query.limit)
    || query.limit < 1
    || query.limit > CANDIDATE_LIMIT_MAX
    || !Number.isInteger(query.requestGeneration)
    || query.requestGeneration < 0
    || /[\r\n]/u.test(query.normalizedQuery)
  ) {
    throw new DocumentLinkSuggestionProviderError(
      "DOCUMENT_LINK_SUGGESTION_INVALID_QUERY",
    );
  }
}

function validateNavigatorResult(
  query: DocumentLinkSuggestionQuery,
  result: DocumentNavigatorResult,
): void {
  if (result.workspaceId !== query.workspaceHandle || result.view !== "Tree") {
    throw new DocumentLinkSuggestionProviderError(
      "DOCUMENT_LINK_SUGGESTION_UNAVAILABLE",
    );
  }
}

function groupBreadcrumb(groups: readonly string[]): string | undefined {
  const labels = groups
    .map((group) => group.trim())
    .filter(Boolean);
  return labels.length > 0 ? labels.join(" › ") : undefined;
}

function closedSnapshot(
  requestGeneration: number,
): DocumentLinkSuggestionSnapshot {
  return Object.freeze({
    status: "Closed",
    requestGeneration,
    candidates: Object.freeze([]),
  });
}

function copyContext(
  context: DocumentLinkSuggestionContext,
): DocumentLinkSuggestionContext {
  return Object.freeze({ ...context });
}

function isCurrentRequest(
  snapshot: DocumentLinkSuggestionSnapshot,
  context: DocumentLinkSuggestionContext,
  requestGeneration: number,
): boolean {
  return snapshot.status === "Loading"
    && snapshot.requestGeneration === requestGeneration
    && snapshot.context !== undefined
    && sameContext(snapshot.context, context);
}

function sameContext(
  left: DocumentLinkSuggestionContext,
  right: DocumentLinkSuggestionContext,
): boolean {
  return left.workspaceHandle === right.workspaceHandle
    && left.documentHandle === right.documentHandle
    && left.from === right.from
    && left.to === right.to
    && left.normalizedQuery === right.normalizedQuery;
}

function firstSelectableIndex(
  candidates: readonly DocumentLinkSuggestion[],
): number | undefined {
  const index = candidates.findIndex(
    (candidate) => candidate.availability === "Selectable",
  );
  return index >= 0 ? index : undefined;
}

function moveSelection(
  snapshot: DocumentLinkSuggestionSnapshot,
  movement: "Next" | "Previous" | "First" | "Last",
): DocumentLinkSuggestionSnapshot {
  if (snapshot.status !== "Ready") return snapshot;
  const selectable = snapshot.candidates
    .map((candidate, index) => ({ candidate, index }))
    .filter(({ candidate }) => candidate.availability === "Selectable")
    .map(({ index }) => index);
  if (selectable.length === 0) return snapshot;
  const currentPosition = selectable.indexOf(snapshot.selectedIndex ?? -1);
  let nextPosition = currentPosition;
  if (movement === "First") nextPosition = 0;
  else if (movement === "Last") nextPosition = selectable.length - 1;
  else if (movement === "Next") nextPosition = (currentPosition + 1) % selectable.length;
  else nextPosition = (currentPosition - 1 + selectable.length) % selectable.length;
  return Object.freeze({
    ...snapshot,
    selectedIndex: selectable[nextPosition],
  });
}
