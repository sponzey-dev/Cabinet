import assert from "node:assert/strict";
import test from "node:test";

import type { KnowledgeGraphView, LocalDesktopCommandClient } from "@sponzey-cabinet/client-core";
import {
  applyOptimisticCurrentDocumentLinks,
  applyDesktopProjectionFreshness,
  applyDesktopGraphResult,
  createDesktopGraphSnapshot,
  HOME_GRAPH_PROJECTION_LIMIT,
  loadDesktopKnowledgeGraph,
  loadDesktopGlobalKnowledgeGraph,
  loadDesktopGlobalKnowledgeGraphToCompletion,
  repairDesktopKnowledgeGraph,
  requestDesktopGraphRepair,
  requestDesktopGraphLoad,
} from "../src/desktop_graph_controller.ts";

test("Graph controller starts the standalone knowledge map in global scope", () => {
  const snapshot = createDesktopGraphSnapshot("workspace-1");

  assert.equal(snapshot.query.scope, "global");
  assert.equal(snapshot.query.centerDocumentId, undefined);
});

test("Graph controller treats an explicit center document load as a local document graph", () => {
  const loading = requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), {
    centerDocumentId: "doc-1",
  });

  assert.equal(loading.state, "Loading");
  assert.equal(loading.query.scope, "local");
  assert.equal(loading.query.centerDocumentId, "doc-1");
});

test("Graph controller loads explicit bounded query into Ready snapshot", async () => {
  let received: unknown;
  const client = {
    async getKnowledgeGraph(query: unknown) {
      received = query;
      return graph("clean");
    },
  } as Pick<LocalDesktopCommandClient, "getKnowledgeGraph">;
  const loading = requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), {
    centerDocumentId: "doc-1",
    depth: 2,
    direction: "outgoing",
    includeUnresolved: false,
    includeAssets: true,
  });

  const ready = await loadDesktopKnowledgeGraph(client, loading);

  assert.equal(ready.state, "Ready");
  assert.equal(ready.graph?.nodes.length, 2);
  assert.deepEqual(received, {
    queryName: "get-knowledge-graph",
    workspaceId: "workspace-1",
    documentId: "doc-1",
    depth: 2,
    direction: "outgoing",
    includeUnresolved: false,
    includeAssets: true,
    nodeLimit: 120,
    edgeLimit: 240,
  });
});

test("Graph controller loads global scope without a center document or fake center", async () => {
  const loading = requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global", centerDocumentId: undefined });
  assert.equal(loading.state, "Loading");
  const ready = await loadDesktopGlobalKnowledgeGraph({ async getGlobalGraph() { return { status: "clean", nodes: [{ id: "doc-1", kind: "document" }], edges: [], candidateCount: 1, filteredCount: 0, sourceRevision: "revision-1", complete: true }; } }, loading);
  assert.equal(ready.state, "Ready");
  assert.equal(ready.graph?.centerDocumentId, undefined);
  assert.equal(ready.selectedNodeId, "doc-1");
  assert.equal(ready.graph?.complete, true);
});

test("Graph controller forwards the bounded global cursor", async () => {
  let received: unknown;
  const first = applyDesktopGraphResult(
    requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), {
      scope: "global",
      centerDocumentId: undefined,
    }),
    1,
    { status: "clean", nodes: [{ id: "doc-1", kind: "document" }], edges: [], candidateCount: 1, filteredCount: 0, sourceRevision: "revision-1", complete: false, nextCursor: "projection-50" },
  );
  const loading = requestDesktopGraphLoad(first, { globalCursor: "projection-50" });

  await loadDesktopGlobalKnowledgeGraph({
    async getGlobalGraph(query) {
      received = query;
      return { status: "clean", nodes: [], edges: [], candidateCount: 0, filteredCount: 0, sourceRevision: "revision-1", complete: true };
    },
  }, loading);

  assert.deepEqual(received, {
    workspaceId: "workspace-1",
    cursor: "projection-50",
    includeUnresolved: true,
    includeAssets: false,
    showOrphans: true,
    existingDocumentsOnly: true,
    projectionLimit: 1_000,
    nodeLimit: 1_000,
    edgeLimit: 2_000,
  });
});

test("Graph controller lets the home summary request a bounded multi-document page", async () => {
  let received: { projectionLimit?: number } | undefined;
  const loading = requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), {
    scope: "global",
  });

  await loadDesktopGlobalKnowledgeGraph({
    async getGlobalGraph(query) {
      received = query;
      return { status: "clean", nodes: [], edges: [], candidateCount: 0, filteredCount: 0, sourceRevision: "revision-1", complete: true };
    },
  }, loading, HOME_GRAPH_PROJECTION_LIMIT);

  assert.equal(received?.projectionLimit, 1_000);
});

test("Graph controller resets global pagination when a node-kind filter changes", () => {
  const ready = applyDesktopGraphResult(
    requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global" }),
    1,
    { status: "clean", nodes: [{ id: "doc-1", kind: "document" }], edges: [], candidateCount: 1, filteredCount: 0, sourceRevision: "revision-1", complete: false, nextCursor: "doc-1" },
  );
  const loading = requestDesktopGraphLoad(ready, {
    includeAssets: true,
    globalCursor: "doc-1",
  });

  assert.equal(loading.query.globalCursor, undefined);
  assert.equal(loading.graph, undefined);
});

test("Graph controller resets global pagination when authoritative document filters change", () => {
  const ready = applyDesktopGraphResult(
    requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global" }),
    1,
    {
      status: "clean",
      nodes: [{ id: "doc-1", kind: "document" }],
      edges: [],
      candidateCount: 1,
      filteredCount: 0,
      sourceRevision: "revision-1",
      complete: false,
      nextCursor: "doc-1",
    },
  );

  for (const patch of [{ showOrphans: false }, { existingDocumentsOnly: false }]) {
    const loading = requestDesktopGraphLoad(ready, { ...patch, globalCursor: "doc-1" });
    assert.equal(loading.query.globalCursor, undefined);
    assert.equal(loading.graph, undefined);
  }
});

test("Graph controller preserves the loaded global graph when session cap is exceeded", async () => {
  const nodes = Array.from({ length: 10_000 }, (_, index) => ({
    id: `doc-${index.toString().padStart(5, "0")}`,
    kind: "document" as const,
  }));
  const first = applyDesktopGraphResult(
    requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global" }),
    1,
    { status: "clean", nodes, edges: [], candidateCount: nodes.length, filteredCount: 0, sourceRevision: "revision-1", complete: false, nextCursor: "doc-09999" },
  );
  const failed = await loadDesktopGlobalKnowledgeGraph({
    async getGlobalGraph() {
      return { status: "clean", nodes: [{ id: "doc-10000", kind: "document" }], edges: [], candidateCount: 1, filteredCount: 0, sourceRevision: "revision-1", complete: true };
    },
  }, requestDesktopGraphLoad(first, { globalCursor: "doc-09999" }));

  assert.equal(failed.state, "Failed");
  assert.equal(failed.errorCode, "GLOBAL_GRAPH_SESSION_LIMIT_EXCEEDED");
  assert.equal(failed.globalLoadState?.phase, "IncompleteCapacity");
  assert.equal(failed.graph?.nodes.length, 10_000);
  assert.equal(failed.selectedNodeId, "doc-00000");
  assert.equal(failed.graph?.nextCursor, "doc-09999");
});

test("Graph controller accumulates global cursor pages without losing selection", async () => {
  const firstLoading = requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), {
    scope: "global",
    centerDocumentId: undefined,
  });
  const first = await loadDesktopGlobalKnowledgeGraph({
    async getGlobalGraph() {
      return {
        status: "clean" as const,
        nodes: [
          { id: "doc-1", kind: "document" },
          {
            id: "doc-2", kind: "document", label: "문서 2", breadcrumbLabel: "",
            availability: "available", canNavigate: true, tags: ["cabinet"],
          },
        ],
        edges: [{ id: "edge-1", sourceId: "doc-1", targetId: "doc-2", kind: "document_link" }],
        candidateCount: 2,
        sourceRevision: "revision-1",
        complete: false,
        nextCursor: "doc-1",
      };
    },
  }, firstLoading);
  const nextLoading = requestDesktopGraphLoad(first, { globalCursor: "doc-1" });
  const complete = await loadDesktopGlobalKnowledgeGraph({
    async getGlobalGraph() {
      return {
        status: "degraded" as const,
        nodes: [
          {
            id: "doc-2", kind: "document", label: "문서 2", breadcrumbLabel: "",
            availability: "available", canNavigate: true, tags: ["cabinet"],
          },
          { id: "doc-3", kind: "document" },
        ],
        edges: [{ id: "edge-2", sourceId: "doc-2", targetId: "doc-3", kind: "document_link" }],
        candidateCount: 2,
        sourceRevision: "revision-1",
        complete: true,
      };
    },
  }, nextLoading);

  assert.equal(complete.state, "Stale");
  assert.deepEqual(complete.graph?.nodes.map((node) => node.id), ["doc-1", "doc-2", "doc-3"]);
  assert.deepEqual(complete.graph?.edges.map((edge) => edge.id), ["edge-1", "edge-2"]);
  assert.equal(complete.graph?.candidateCount, 3);
  assert.equal(complete.graph?.nextCursor, undefined);
  assert.equal(complete.graph?.complete, true);
  assert.equal(complete.graph?.sourceRevision, "revision-1");
  assert.equal(complete.selectedNodeId, "doc-1");
});

test("Graph controller rejects conflicting identity in a global continuation page", async () => {
  const first = await loadDesktopGlobalKnowledgeGraph({
    async getGlobalGraph() {
      return { status: "clean" as const, nodes: [{ id: "same", kind: "document" }], edges: [], candidateCount: 1, filteredCount: 0, sourceRevision: "revision-1", complete: false, nextCursor: "same" };
    },
  }, requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global" }));
  const failed = await loadDesktopGlobalKnowledgeGraph({
    async getGlobalGraph() {
      return { status: "clean" as const, nodes: [{ id: "same", kind: "attachment" }], edges: [], candidateCount: 1, filteredCount: 0, sourceRevision: "revision-1", complete: true };
    },
  }, requestDesktopGraphLoad(first, { globalCursor: "same" }));

  assert.equal(failed.state, "Failed");
  assert.equal(failed.errorCode, "GLOBAL_GRAPH_PAGE_CONFLICT");
  assert.equal(failed.graph?.nodes[0]?.kind, "document");
});

test("Graph controller rejects a continuation from a different source revision", async () => {
  const first = await loadDesktopGlobalKnowledgeGraph({
    async getGlobalGraph() {
      return {
        status: "clean" as const,
        nodes: [{ id: "doc-1", kind: "document" as const }],
        edges: [],
        candidateCount: 1,
        sourceRevision: "revision-1",
        complete: false,
        nextCursor: "opaque-next",
      };
    },
  }, requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global" }));

  const failed = await loadDesktopGlobalKnowledgeGraph({
    async getGlobalGraph() {
      return {
        status: "clean" as const,
        nodes: [{ id: "doc-2", kind: "document" as const }],
        edges: [],
        candidateCount: 1,
        sourceRevision: "revision-2",
        complete: true,
      };
    },
  }, requestDesktopGraphLoad(first, { globalCursor: "opaque-next" }));

  assert.equal(failed.state, "Failed");
  assert.equal(failed.errorCode, "GLOBAL_GRAPH_SNAPSHOT_CHANGED");
  assert.deepEqual(failed.graph?.nodes.map((node) => node.id), ["doc-1"]);
  assert.equal(failed.graph?.complete, false);
});

test("Graph controller automatically loads every authoritative global page including isolated documents", async () => {
  const cursors: Array<string | undefined> = [];
  const complete = await loadDesktopGlobalKnowledgeGraphToCompletion({
    async getGlobalGraph(query) {
      cursors.push(query.cursor);
      if (!query.cursor) {
        return {
          status: "clean" as const,
          nodes: [{ id: "isolated-1", kind: "document" as const }],
          edges: [],
          candidateCount: 1,
          sourceRevision: "revision-1",
          complete: false,
          nextCursor: "opaque-page-2",
        };
      }
      return {
        status: "clean" as const,
        nodes: [{ id: "isolated-2", kind: "document" as const }],
        edges: [],
        candidateCount: 1,
        sourceRevision: "revision-1",
        complete: true,
      };
    },
  }, requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global" }));

  assert.deepEqual(cursors, [undefined, "opaque-page-2"]);
  assert.equal(complete.state, "Ready");
  assert.equal(complete.globalLoadState?.phase, "Complete");
  assert.equal(complete.globalLoadState?.hasVerifiedGraph, true);
  assert.equal(complete.graph?.complete, true);
  assert.deepEqual(complete.graph?.nodes.map((node) => node.id), ["isolated-1", "isolated-2"]);
  assert.equal(complete.graph?.candidateCount, 2);
});

test("Graph controller restarts once from the first page after a changed snapshot", async () => {
  let firstPageCalls = 0;
  const complete = await loadDesktopGlobalKnowledgeGraphToCompletion({
    async getGlobalGraph(query) {
      if (!query.cursor) {
        firstPageCalls += 1;
        return firstPageCalls === 1
          ? {
            status: "clean" as const,
            nodes: [{ id: "old", kind: "document" as const }],
            edges: [],
            candidateCount: 1,
            sourceRevision: "revision-old",
            complete: false,
            nextCursor: "old-page-2",
          }
          : {
            status: "clean" as const,
            nodes: [{ id: "current", kind: "document" as const }],
            edges: [],
            candidateCount: 1,
            sourceRevision: "revision-current",
            complete: true,
          };
      }
      throw Object.assign(new Error("snapshot changed"), {
        code: "SNAPSHOT_CHANGED",
        retryable: true,
      });
    },
  }, requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global" }));

  assert.equal(firstPageCalls, 2);
  assert.equal(complete.state, "Ready");
  assert.equal(complete.globalLoadState?.phase, "Complete");
  assert.equal(complete.globalLoadState?.generation, 2);
  assert.deepEqual(complete.graph?.nodes.map((node) => node.id), ["current"]);
});

test("Graph controller stops repeated opaque cursors as explicit incomplete failure", async () => {
  const failed = await loadDesktopGlobalKnowledgeGraphToCompletion({
    async getGlobalGraph(query) {
      return {
        status: "clean" as const,
        nodes: [{ id: query.cursor ? "doc-2" : "doc-1", kind: "document" as const }],
        edges: [],
        candidateCount: 1,
        sourceRevision: "revision-1",
        complete: false,
        nextCursor: "repeated-cursor",
      };
    },
  }, requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global" }));

  assert.equal(failed.state, "Failed");
  assert.equal(failed.errorCode, "GLOBAL_GRAPH_CURSOR_STALLED");
  assert.equal(failed.globalLoadState?.phase, "Stale");
  assert.equal(failed.globalLoadState?.hasVerifiedGraph, true);
  assert.equal(failed.graph?.complete, false);
  assert.equal(JSON.stringify(failed).includes("repeated-cursor"), true);
  assert.equal(failed.errorCode?.includes("repeated-cursor"), false);
});

test("Graph controller preserves the last verified graph after native snapshot or capacity failure", async () => {
  for (const errorCode of ["SNAPSHOT_CHANGED", "CAPACITY_EXCEEDED"]) {
    const first = await loadDesktopGlobalKnowledgeGraph({
      async getGlobalGraph() {
        return {
          status: "clean" as const,
          nodes: [{ id: "doc-1", kind: "document" as const }],
          edges: [],
          candidateCount: 1,
          sourceRevision: "revision-1",
          complete: false,
          nextCursor: "opaque-next",
        };
      },
    }, requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { scope: "global" }));
    const loading = requestDesktopGraphLoad(first, { globalCursor: "opaque-next" });
    const failed = await loadDesktopGlobalKnowledgeGraph({
      async getGlobalGraph() {
        throw Object.assign(new Error(errorCode), { code: errorCode, retryable: false });
      },
    }, loading);

    assert.equal(failed.state, "Failed");
    assert.equal(failed.errorCode, errorCode);
    assert.deepEqual(failed.graph?.nodes.map((node) => node.id), ["doc-1"]);
    assert.equal(failed.graph?.complete, false);
    assert.equal(failed.selectedNodeId, "doc-1");
  }
});

test("Graph controller distinguishes Empty, Stale, and safe Failed states", async () => {
  const base = requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), {
    centerDocumentId: "doc-1",
  });
  const empty = applyDesktopGraphResult(base, base.generation, { ...graph("clean"), nodes: [], edges: [] });
  const stale = applyDesktopGraphResult(base, base.generation, graph("degraded"));
  const failed = await loadDesktopKnowledgeGraph({
    async getKnowledgeGraph() { throw new Error("/Users/private/raw"); },
  }, base);

  assert.equal(empty.state, "Empty");
  assert.equal(stale.state, "Stale");
  assert.equal(failed.state, "Failed");
  assert.equal(failed.errorCode, "COMMAND_BRIDGE_FAILED");
  assert.equal(JSON.stringify(failed).includes("/Users/private"), false);
});

test("Graph controller ignores stale generation completion", () => {
  const first = requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { centerDocumentId: "doc-1" });
  const second = requestDesktopGraphLoad(first, { depth: 2 });
  const unchanged = applyDesktopGraphResult(second, first.generation, graph("clean"));

  assert.strictEqual(unchanged, second);
  assert.equal(unchanged.state, "Loading");
});

test("Graph controller uses native freshness for Ready, Stale, Repairing, and Failed", () => {
  const loading = requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { centerDocumentId: "doc-1" });
  const graphReady = applyDesktopGraphResult(loading, loading.generation, graph("degraded"));
  const ready = applyDesktopProjectionFreshness(graphReady, graphReady.generation, freshness("ready"));
  const stale = applyDesktopProjectionFreshness(ready, ready.generation, freshness("stale"));
  const repairing = applyDesktopProjectionFreshness(stale, stale.generation, freshness("repairing"));
  const failed = applyDesktopProjectionFreshness(repairing, repairing.generation, freshness("failed"));

  assert.equal(ready.state, "Ready");
  assert.equal(stale.state, "Stale");
  assert.equal(repairing.state, "Repairing");
  assert.equal(failed.state, "Failed");
  assert.equal(failed.errorCode, "PROJECTION_REPAIR_FAILED");
});

test("Graph controller reflects current wikilink edits immediately before durable projection sync", () => {
  const ready = applyDesktopGraphResult(
    requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { centerDocumentId: "doc-1" }),
    1,
    graph("clean"),
  );

  const optimistic = applyOptimisticCurrentDocumentLinks(ready, {
    workspaceId: "workspace-1",
    documentId: "doc-1",
    title: "현재 문서",
    body: "# 현재 문서\n\n[[새 문서]] 그리고 [[doc-2|기존 문서]]",
  });

  assert.equal(optimistic.state, "Ready");
  assert.equal(optimistic.generation, ready.generation + 1);
  assert.deepEqual(
    optimistic.graph?.nodes.map((node) => [node.kind, node.label, node.availability, node.canNavigate]),
    [
      ["document", undefined, undefined, undefined],
      ["document", undefined, undefined, undefined],
      ["unresolved_link", "새 문서", "missing", false],
    ],
  );
  assert.deepEqual(
    optimistic.graph?.edges.map((edge) => [edge.sourceId, edge.targetId, edge.kind]),
    [
      ["doc-1", "optimistic-unresolved:%EC%83%88%20%EB%AC%B8%EC%84%9C", "document_link"],
      ["doc-1", "doc-2", "document_link"],
    ],
  );
  assert.equal(JSON.stringify(optimistic).includes(".md"), false);
});

test("Graph controller removes stale outgoing wikilinks from the optimistic graph", () => {
  const ready = applyDesktopGraphResult(
    requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { centerDocumentId: "doc-1" }),
    1,
    graph("clean"),
  );

  const optimistic = applyOptimisticCurrentDocumentLinks(ready, {
    workspaceId: "workspace-1",
    documentId: "doc-1",
    title: "현재 문서",
    body: "# 현재 문서\n\n링크 없음",
  });

  assert.equal(optimistic.state, "Ready");
  assert.deepEqual(optimistic.graph?.edges, []);
  assert.deepEqual(optimistic.graph?.nodes.map((node) => node.id), ["doc-1", "doc-2"]);
});

test("Graph repair runs reindex, worker, freshness, and graph reload in order", async () => {
  const calls: string[] = [];
  const loaded = applyDesktopGraphResult(
    requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { centerDocumentId: "doc-1" }),
    1,
    graph("degraded"),
  );
  const repairing = requestDesktopGraphRepair(loaded);
  assert.equal(repairing.state, "Repairing");

  const result = await repairDesktopKnowledgeGraph({
    async startRepair() { calls.push("start"); return operation("repair-1", "queued"); },
    async runRepair(_workspace, operationId) { calls.push(`run:${operationId}`); return operation(operationId, "succeeded"); },
    async getRepairStatus(_workspace, operationId) { calls.push(`status:${operationId}`); return operation(operationId, "succeeded"); },
    async getFreshness() { calls.push("freshness"); return freshness("ready"); },
  }, {
    async getKnowledgeGraph() { calls.push("graph"); return graph("clean"); },
  }, repairing);

  assert.deepEqual(calls, ["start", "run:repair-1", "status:repair-1", "freshness", "graph"]);
  assert.equal(result.state, "Ready");
});

test("Graph repair maps safe retryable transport failure", async () => {
  const repairing = requestDesktopGraphRepair(applyDesktopGraphResult(
    requestDesktopGraphLoad(createDesktopGraphSnapshot("workspace-1"), { centerDocumentId: "doc-1" }),
    1,
    graph("degraded"),
  ));
  const result = await repairDesktopKnowledgeGraph({
    async startRepair() { throw Object.assign(new Error("private"), { code: "projection.reindex.unavailable", retryable: true }); },
    async runRepair() { throw new Error("not called"); },
    async getRepairStatus() { throw new Error("not called"); },
    async getFreshness() { throw new Error("not called"); },
  }, { async getKnowledgeGraph() { throw new Error("not called"); } }, repairing);

  assert.equal(result.state, "Failed");
  assert.equal(result.errorCode, "projection.reindex.unavailable");
  assert.equal(result.retryable, true);
  assert.equal(JSON.stringify(result).includes("private"), false);
});

function graph(status: KnowledgeGraphView["status"]): KnowledgeGraphView {
  return {
    centerDocumentId: "doc-1",
    status,
    nodes: [
      { id: "doc-1", kind: "document" },
      { id: "doc-2", kind: "document" },
    ],
    edges: [{ id: "edge-1", sourceId: "doc-1", targetId: "doc-2", kind: "document_link" }],
    stats: { candidateCount: 2, filteredCount: 0 },
    freshnessRevision: "version-1",
  };
}

function operation(operationId: string, state: "queued" | "succeeded") {
  return { operationId, state, attempt: state === "queued" ? 0 : 1, completedUnits: state === "queued" ? 0 : 3, totalUnits: 3 } as const;
}

function freshness(state: "ready" | "stale" | "repairing" | "failed") {
  return {
    state,
    currentVersionId: "version-1",
    projections: [{ kind: "Graph", state }],
  } as const;
}
