import assert from "node:assert/strict";
import test from "node:test";

import { selectHomeGraphSummary } from "../src/home_graph_summary.ts";
import type { GraphDisplayNode } from "../src/graph_display_presenter.ts";

function node(identity: string, label: string, kind: GraphDisplayNode["kind"] = "document"): GraphDisplayNode {
  return {
    identity,
    label,
    kind,
    breadcrumbLabel: "",
    kindLabel: kind === "document" ? "문서" : "첨부 파일",
    state: "resolved",
    canNavigate: true,
    tags: [],
  };
}

test("home graph summary selects a deterministic bounded high-degree subgraph", () => {
  const nodes = [
    node("doc-z", "Z 문서"),
    node("doc-c", "C 문서"),
    node("doc-b", "B 문서"),
    node("doc-a", "A 문서"),
    node("doc-d", "D 문서"),
    node("doc-e", "E 문서"),
    node("doc-f", "F 문서"),
  ];
  const edges = [
    { id: "edge-z-a", sourceId: "doc-z", targetId: "doc-a", kind: "document_link" as const },
    { id: "edge-z-b", sourceId: "doc-z", targetId: "doc-b", kind: "document_link" as const },
    { id: "edge-z-c", sourceId: "doc-z", targetId: "doc-c", kind: "document_link" as const },
    { id: "edge-a-b", sourceId: "doc-a", targetId: "doc-b", kind: "document_link" as const },
    { id: "edge-d-f", sourceId: "doc-d", targetId: "doc-f", kind: "document_link" as const },
  ];

  const summary = selectHomeGraphSummary(nodes, edges);

  assert.deepEqual(summary.nodes.map((item) => item.identity), [
    "doc-z", "doc-a", "doc-b", "doc-c", "doc-d", "doc-f",
  ]);
  assert.deepEqual(summary.edges.map((edge) => edge.id), [
    "edge-z-a", "edge-z-b", "edge-z-c", "edge-a-b", "edge-d-f",
  ]);
});

test("home graph summary disables non-document navigation and rejects invalid limits", () => {
  const attachment = node("asset-secret", "첨부 이미지", "attachment");
  const document = node("doc-a", "문서");

  assert.equal(selectHomeGraphSummary([attachment, document], [], 2).nodes[1]?.canNavigate, false);
  assert.throws(() => selectHomeGraphSummary([document], [], 0), /HOME_GRAPH_SUMMARY_LIMIT_INVALID/);
});
