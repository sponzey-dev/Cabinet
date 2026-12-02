import assert from "node:assert/strict";
import test from "node:test";
import { performance } from "node:perf_hooks";

import {
  createDesktopGraphSnapshot,
  loadDesktopGlobalKnowledgeGraphToCompletion,
  requestDesktopGraphLoad,
} from "../src/desktop_graph_controller.ts";

test("Global Graph 10-page completion p95 stays below 300ms for 1000 documents", async () => {
  const pageSize = 100;
  const pageCount = 10;
  const pages = Array.from({ length: pageCount }, (_, pageIndex) => ({
    status: "clean" as const,
    nodes: Object.freeze(Array.from({ length: pageSize }, (_, itemIndex) => {
      const index = pageIndex * pageSize + itemIndex;
      return Object.freeze({
        id: `doc-${index.toString().padStart(4, "0")}`,
        kind: "document" as const,
        label: `문서 ${index}`,
        breadcrumbLabel: "프로젝트",
        availability: "available" as const,
        canNavigate: true,
      });
    })),
    edges: Object.freeze([]),
    candidateCount: pageSize,
    sourceRevision: "a".repeat(64),
    complete: pageIndex === pageCount - 1,
    ...(pageIndex === pageCount - 1
      ? {}
      : { nextCursor: `page-${pageIndex + 1}` }),
  }));
  const samples: number[] = [];

  for (let sample = 0; sample < 50; sample += 1) {
    const requestedPages: number[] = [];
    const started = performance.now();
    const result = await loadDesktopGlobalKnowledgeGraphToCompletion({
      async getGlobalGraph(query) {
        const pageIndex = query.cursor ? Number(query.cursor.slice("page-".length)) : 0;
        requestedPages.push(pageIndex);
        return pages[pageIndex]!;
      },
    }, requestDesktopGraphLoad(
      createDesktopGraphSnapshot("workspace-1"),
      { scope: "global" },
    ));
    samples.push(performance.now() - started);
    assert.equal(result.graph?.complete, true);
    assert.equal(result.graph?.nodes.length, 1_000);
    assert.deepEqual(requestedPages, Array.from({ length: pageCount }, (_, index) => index));
    assert.equal(new Set(result.graph!.nodes.map((node) => node.id)).size, 1_000);
    for (const node of result.graph!.nodes) {
      const index = Number(node.id.slice("doc-".length));
      assert.equal(node.label, `문서 ${index}`);
      assert.equal(node.availability, "available");
      assert.equal(node.canNavigate, true);
    }
  }

  samples.sort((left, right) => left - right);
  const p95 = samples[Math.ceil(samples.length * 0.95) - 1] ?? Infinity;
  console.log(
    `global_graph_completion_documents=1000 pages=10 page_size=100 samples=50 p95_ms=${p95.toFixed(3)}`,
  );
  assert.ok(p95 < 300, `Global Graph completion p95=${p95.toFixed(3)}ms`);
});
