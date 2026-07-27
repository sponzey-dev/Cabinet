import assert from "node:assert/strict";
import test from "node:test";

import type { GraphDisplayNode } from "../src/graph_display_presenter.ts";
import { expandTopologyTagNodes } from "../src/topology_tag_node_projection.ts";

const nodes: readonly GraphDisplayNode[] = Object.freeze([
  Object.freeze({
    identity: "opaque-document-a",
    kind: "document",
    label: "설계 개요",
    breadcrumbLabel: "프로젝트",
    kindLabel: "문서",
    state: "resolved",
    canNavigate: true,
    tags: Object.freeze(["cabinet", "지식/설계", "cabinet"]),
  }),
  Object.freeze({
    identity: "opaque-document-b",
    kind: "document",
    label: "구현 기록",
    breadcrumbLabel: "프로젝트",
    kindLabel: "문서",
    state: "resolved",
    canNavigate: true,
    tags: Object.freeze(["cabinet"]),
  }),
]);

const edges = Object.freeze([
  Object.freeze({
    id: "opaque-edge",
    sourceId: "opaque-document-a",
    targetId: "opaque-document-b",
    kind: "document_link" as const,
  }),
]);

test("tag projection creates deterministic deduplicated non-navigable tag nodes", () => {
  const projected = expandTopologyTagNodes(nodes, edges, true);

  assert.deepEqual(
    projected.nodes.filter((node) => node.kind === "tag").map((node) => [
      node.label,
      node.kindLabel,
      node.canNavigate,
      node.tags,
    ]),
    [
      ["#cabinet", "태그", false, ["cabinet"]],
      ["#지식/설계", "태그", false, ["지식/설계"]],
    ],
  );
  assert.deepEqual(
    projected.edges.filter((edge) => edge.kind === "tag_relation").map((edge) => [
      edge.sourceId,
      projected.nodes.find((node) => node.identity === edge.targetId)?.label,
    ]),
    [
      ["opaque-document-a", "#cabinet"],
      ["opaque-document-a", "#지식/설계"],
      ["opaque-document-b", "#cabinet"],
    ],
  );
  assert.equal(projected.nodes.some((node) => node.label.includes("opaque-document")), false);
});

test("tag projection disabled preserves the source topology without changing count semantics", () => {
  const projected = expandTopologyTagNodes(nodes, edges, false);
  assert.equal(projected.nodes, nodes);
  assert.equal(projected.edges, edges);
});
