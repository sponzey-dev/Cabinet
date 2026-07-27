import type { GraphDisplayNode } from "./graph_display_presenter.ts";
import type { TopologyDisplayEdgeInput } from "./topology_visual_orchestrator.ts";

export interface HomeGraphSummary {
  readonly nodes: readonly GraphDisplayNode[];
  readonly edges: readonly TopologyDisplayEdgeInput[];
}

export function selectHomeGraphSummary(
  nodes: readonly GraphDisplayNode[],
  edges: readonly TopologyDisplayEdgeInput[],
  limit = 6,
): HomeGraphSummary {
  if (!Number.isSafeInteger(limit) || limit < 1) {
    throw new Error("HOME_GRAPH_SUMMARY_LIMIT_INVALID");
  }
  const degree = new Map<string, number>();
  for (const edge of edges) {
    degree.set(edge.sourceId, (degree.get(edge.sourceId) ?? 0) + 1);
    degree.set(edge.targetId, (degree.get(edge.targetId) ?? 0) + 1);
  }
  const selected = [...nodes]
    .sort((left, right) =>
      (degree.get(right.identity) ?? 0) - (degree.get(left.identity) ?? 0)
      || compareText(left.label, right.label)
      || compareText(left.identity, right.identity))
    .slice(0, limit)
    .map((node) => node.kind === "document"
      ? node
      : Object.freeze({ ...node, canNavigate: false }));
  const identities = new Set(selected.map((node) => node.identity));
  return Object.freeze({
    nodes: Object.freeze(selected),
    edges: Object.freeze(edges.filter((edge) =>
      identities.has(edge.sourceId) && identities.has(edge.targetId))),
  });
}

function compareText(left: string, right: string): number {
  return left < right ? -1 : left > right ? 1 : 0;
}
