import assert from "node:assert/strict";
import test from "node:test";

import type {
  DocumentNavigatorQuery,
  DocumentNavigatorResult,
} from "@sponzey-cabinet/client-core";

import {
  createDocumentLinkSuggestionController,
  createIndexedDocumentLinkSuggestionProvider,
  DocumentLinkSuggestionProviderError,
  type DocumentLinkSuggestionContext,
  type DocumentLinkSuggestionQuery,
  type DocumentLinkSuggestionResult,
} from "../src/document_link_suggestion_controller.ts";

test("indexed provider uses an explicit bounded workspace query and maps safe title candidates", async () => {
  const calls: DocumentNavigatorQuery[] = [];
  const client = {
    async getDocumentNavigator(query: DocumentNavigatorQuery): Promise<DocumentNavigatorResult> {
      calls.push(query);
      return {
        workspaceId: "workspace-1",
        view: "Tree",
        state: "Ready",
        nextCursor: "64",
        items: [
          {
            documentId: "current-doc",
            title: "현재 문서",
            path: "private/current.md",
            collections: ["프로젝트"],
            tags: [],
            favorite: false,
          },
          ...Array.from({ length: 12 }, (_, index) => ({
            documentId: `doc-${index}`,
            title: index === 3 ? "Cabinet" : `Cabinet 문서 ${index}`,
            path: `private/doc-${index}.md`,
            collections: index === 0 ? ["프로젝트", "설계"] : [],
            tags: [],
            favorite: false,
          })),
        ],
      };
    },
  };
  const provider = createIndexedDocumentLinkSuggestionProvider(client);

  const result = await provider.search({
    workspaceHandle: "workspace-1",
    currentDocumentHandle: "current-doc",
    normalizedQuery: "cabinet",
    limit: 8,
    requestGeneration: 7,
  });

  assert.deepEqual(calls, [{
    workspaceId: "workspace-1",
    view: "Tree",
    filter: "cabinet",
    limit: 64,
  }]);
  assert.equal(result.requestGeneration, 7);
  assert.equal(result.completeness, "BoundedMatchSet");
  assert.equal(result.candidates.length, 8);
  assert.equal(result.candidates[0]?.title, "Cabinet");
  assert.ok(result.candidates.every((candidate) => candidate.documentHandle !== "current-doc"));
  assert.equal(
    result.candidates.find((candidate) => candidate.documentHandle === "doc-0")?.contextLabel,
    "프로젝트 › 설계",
  );
  assert.doesNotMatch(
    JSON.stringify(result.candidates.map(({ documentHandle: _handle, ...visible }) => visible)),
    /private|\.md/,
  );
});

test("indexed provider reports a complete window and stable failures without leaking query text", async () => {
  const complete = createIndexedDocumentLinkSuggestionProvider({
    async getDocumentNavigator(): Promise<DocumentNavigatorResult> {
      return {
        workspaceId: "workspace-1",
        view: "Tree",
        state: "EmptyResult",
        items: [],
      };
    },
  });
  const result = await complete.search(query("민감한 검색어", 3));
  assert.equal(result.completeness, "CompleteMatchSet");
  assert.deepEqual(result.candidates, []);

  const degraded = createIndexedDocumentLinkSuggestionProvider({
    async getDocumentNavigator(): Promise<DocumentNavigatorResult> {
      return {
        workspaceId: "workspace-1",
        view: "Tree",
        state: "Degraded",
        items: [],
      };
    },
  });
  await assert.rejects(
    degraded.search(query("노출되면 안 됨", 4)),
    (error: unknown) => {
      assert.ok(error instanceof DocumentLinkSuggestionProviderError);
      assert.equal(error.code, "DOCUMENT_LINK_SUGGESTION_UNAVAILABLE");
      assert.doesNotMatch(error.message, /노출되면 안 됨/);
      return true;
    },
  );
});

test("indexed provider exposes explicit invalidation without polling or hidden global events", () => {
  const provider = createIndexedDocumentLinkSuggestionProvider({
    async getDocumentNavigator(): Promise<DocumentNavigatorResult> {
      return {
        workspaceId: "workspace-1",
        view: "Tree",
        state: "EmptyResult",
        items: [],
      };
    },
  });
  let notifications = 0;
  const unsubscribe = provider.subscribeInvalidation(() => {
    notifications += 1;
  });

  provider.invalidate();
  assert.equal(notifications, 1);
  unsubscribe();
  provider.invalidate();
  assert.equal(notifications, 1);
});

test("controller ignores stale query completion and accepts only the current generation and range", async () => {
  const pending = new Map<number, ReturnType<typeof deferredResult>>();
  const provider = {
    search(query: DocumentLinkSuggestionQuery): Promise<DocumentLinkSuggestionResult> {
      const deferred = deferredResult();
      pending.set(query.requestGeneration, deferred);
      return deferred.promise;
    },
  };
  const controller = createDocumentLinkSuggestionController(provider);
  const firstContext = context("doc-a", 5, 9, "캐");
  const secondContext = context("doc-a", 5, 10, "캐비");

  const firstLoad = controller.dispatch({ type: "TriggerDetected", context: firstContext });
  const firstGeneration = controller.snapshot().requestGeneration;
  const secondLoad = controller.dispatch({ type: "QueryChanged", context: secondContext });
  const secondGeneration = controller.snapshot().requestGeneration;
  assert.equal(controller.snapshot().status, "Loading");
  assert.ok(secondGeneration > firstGeneration);

  pending.get(firstGeneration)?.resolve(result(firstGeneration, "오래된 후보"));
  await firstLoad;
  assert.equal(controller.snapshot().status, "Loading");
  assert.equal(controller.snapshot().context?.normalizedQuery, "캐비");

  pending.get(secondGeneration)?.resolve(result(secondGeneration, "캐비닛 설계"));
  await secondLoad;
  assert.equal(controller.snapshot().status, "Ready");
  assert.equal(controller.snapshot().candidates[0]?.title, "캐비닛 설계");
  assert.equal(controller.snapshot().context?.to, 10);
});

test("controller refreshes an active query after catalog invalidation and rejects pre-mutation completion", async () => {
  const pending = new Map<number, ReturnType<typeof deferredResult>>();
  const provider = {
    search(query: DocumentLinkSuggestionQuery): Promise<DocumentLinkSuggestionResult> {
      const deferred = deferredResult();
      pending.set(query.requestGeneration, deferred);
      return deferred.promise;
    },
  };
  const controller = createDocumentLinkSuggestionController(provider);
  const active = context("doc-a", 2, 5, "캐");
  const initialLoad = controller.dispatch({ type: "TriggerDetected", context: active });
  const initialGeneration = controller.snapshot().requestGeneration;
  const refresh = controller.dispatch({ type: "CatalogInvalidated" });
  const refreshedGeneration = controller.snapshot().requestGeneration;

  assert.ok(refreshedGeneration > initialGeneration);
  assert.equal(controller.snapshot().status, "Loading");
  pending.get(initialGeneration)?.resolve(result(initialGeneration, "삭제된 후보"));
  await initialLoad;
  assert.equal(controller.snapshot().status, "Loading");
  pending.get(refreshedGeneration)?.resolve(result(refreshedGeneration, "새 후보"));
  await refresh;
  assert.equal(controller.snapshot().status, "Ready");
  assert.equal(controller.snapshot().candidates[0]?.title, "새 후보");

  await controller.dispatch({ type: "Dismissed" });
  const callCount = pending.size;
  await controller.dispatch({ type: "CatalogInvalidated" });
  assert.equal(pending.size, callCount);
});

test("controller waits for composition end and close invalidates an outstanding request", async () => {
  const calls: DocumentLinkSuggestionQuery[] = [];
  const deferred = deferredResult();
  const provider = {
    search(query: DocumentLinkSuggestionQuery): Promise<DocumentLinkSuggestionResult> {
      calls.push(query);
      return deferred.promise;
    },
  };
  const controller = createDocumentLinkSuggestionController(provider);
  await controller.dispatch({ type: "CompositionStarted" });
  await controller.dispatch({
    type: "TriggerDetected",
    context: context("doc-a", 2, 5, "캐"),
  });
  assert.equal(controller.snapshot().status, "AwaitingQuery");
  assert.equal(calls.length, 0);

  const loading = controller.dispatch({
    type: "CompositionEnded",
    context: context("doc-a", 2, 5, "캐"),
  });
  assert.equal(controller.snapshot().status, "Loading");
  assert.equal(calls.length, 1);
  await controller.dispatch({ type: "DocumentChanged" });
  deferred.resolve(result(calls[0]!.requestGeneration, "캐비닛"));
  await loading;

  assert.equal(controller.snapshot().status, "Closed");
  assert.deepEqual(controller.snapshot().candidates, []);
});

test("controller maps provider rejection to a stable failed state", async () => {
  const controller = createDocumentLinkSuggestionController({
    async search(): Promise<DocumentLinkSuggestionResult> {
      throw new Error("raw query and document content");
    },
  });

  await controller.dispatch({
    type: "TriggerDetected",
    context: context("doc-a", 0, 4, "문서"),
  });

  assert.equal(controller.snapshot().status, "Failed");
  assert.equal(controller.snapshot().errorCode, "DOCUMENT_LINK_SUGGESTION_FAILED");
  assert.equal(JSON.stringify(controller.snapshot()).includes("raw query"), false);
});

test("controller selection navigation skips ambiguous candidates and remains bounded", async () => {
  const controller = createDocumentLinkSuggestionController({
    async search(request): Promise<DocumentLinkSuggestionResult> {
      return {
        requestGeneration: request.requestGeneration,
        completeness: "CompleteMatchSet",
        candidates: [
          {
            documentHandle: "duplicate",
            title: "중복 제목",
            availability: "Ambiguous",
          },
          {
            documentHandle: "selectable-a",
            title: "선택 A",
            availability: "Selectable",
            insertionText: "[[선택 A]]",
          },
          {
            documentHandle: "selectable-b",
            title: "선택 B",
            availability: "Selectable",
            insertionText: "[[선택 B]]",
          },
        ],
      };
    },
  });
  await controller.dispatch({
    type: "TriggerDetected",
    context: context("doc-a", 0, 2, ""),
  });
  assert.equal(controller.snapshot().selectedIndex, 1);
  await controller.dispatch({ type: "SelectionMoved", movement: "Next" });
  assert.equal(controller.snapshot().selectedIndex, 2);
  await controller.dispatch({ type: "SelectionMoved", movement: "Next" });
  assert.equal(controller.snapshot().selectedIndex, 1);
  await controller.dispatch({ type: "SelectionMoved", movement: "Last" });
  assert.equal(controller.snapshot().selectedIndex, 2);
});

test("provider and controller source contain no hidden environment DOM transport or logging access", async () => {
  const source = await import("node:fs/promises").then((fs) =>
    fs.readFile(
      new URL("../src/document_link_suggestion_controller.ts", import.meta.url),
      "utf8",
    )
  );
  for (const forbidden of [
    "process.env",
    "localStorage",
    "sessionStorage",
    "window.",
    "document.",
    "__TAURI__",
    "console.",
  ]) {
    assert.equal(source.includes(forbidden), false, forbidden);
  }
});

function query(normalizedQuery: string, requestGeneration: number): DocumentLinkSuggestionQuery {
  return {
    workspaceHandle: "workspace-1",
    currentDocumentHandle: "current-doc",
    normalizedQuery,
    limit: 8,
    requestGeneration,
  };
}

function context(
  documentHandle: string,
  from: number,
  to: number,
  normalizedQuery: string,
): DocumentLinkSuggestionContext {
  return {
    workspaceHandle: "workspace-1",
    documentHandle,
    from,
    to,
    normalizedQuery,
  };
}

function result(requestGeneration: number, title: string): DocumentLinkSuggestionResult {
  return {
    requestGeneration,
    completeness: "CompleteMatchSet",
    candidates: [{
      documentHandle: `handle-${requestGeneration}`,
      title,
      availability: "Selectable",
      insertionText: `[[${title}]]`,
    }],
  };
}

function deferredResult(): {
  readonly promise: Promise<DocumentLinkSuggestionResult>;
  readonly resolve: (result: DocumentLinkSuggestionResult) => void;
} {
  let resolve!: (result: DocumentLinkSuggestionResult) => void;
  const promise = new Promise<DocumentLinkSuggestionResult>((next) => {
    resolve = next;
  });
  return { promise, resolve };
}
