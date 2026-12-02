import type { GraphDisplayNode } from "./graph_display_presenter.ts";
import type { TopologyDisplayEdgeInput } from "./topology_visual_orchestrator.ts";

export interface TopologyTagNodeProjection {
  readonly nodes: readonly GraphDisplayNode[];
  readonly edges: readonly TopologyDisplayEdgeInput[];
}

export function expandTopologyTagNodes(
  nodes: readonly GraphDisplayNode[],
  edges: readonly TopologyDisplayEdgeInput[],
  includeTags: boolean,
): TopologyTagNodeProjection {
  if (!includeTags) return Object.freeze({ nodes, edges });

  const tagNames = [...new Set(nodes.flatMap((node) => node.kind === "document" ? node.tags : []))]
    .filter((tag) => tag.trim().length > 0)
    .sort();
  const identities = new Map(tagNames.map((tag) => [tag, `presentation-tag:${encodeURIComponent(tag)}`]));
  const tagNodes = tagNames.map((tag) => Object.freeze({
    identity: identities.get(tag)!,
    kind: "tag" as const,
    label: `#${tag}`,
    breadcrumbLabel: "",
    kindLabel: "태그",
    state: "resolved" as const,
    canNavigate: false,
    tags: Object.freeze([tag]),
  }));
  const tagEdges = nodes.flatMap((node) => node.kind !== "document"
    ? []
    : [...new Set(node.tags)]
      .filter((tag) => identities.has(tag))
      .sort()
      .map((tag) => Object.freeze({
        id: `presentation-tag-edge:${encodeURIComponent(node.identity)}:${encodeURIComponent(tag)}`,
        sourceId: node.identity,
        targetId: identities.get(tag)!,
        kind: "tag_relation" as const,
      })));

  return Object.freeze({
    nodes: Object.freeze([...nodes, ...tagNodes]),
    edges: Object.freeze([...edges, ...tagEdges]),
  });
}
