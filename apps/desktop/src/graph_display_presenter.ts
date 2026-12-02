import type { KnowledgeGraphNodeView } from "@sponzey-cabinet/client-core";
import type { DisplayReferenceState } from "./display_reference_resolver.ts";
import type { TopologyNodeColorToken } from "./topology_renderer_port.ts";
import { matchesTopologySafeQuery, parseTopologySafeQuery } from "./topology_safe_query.ts";

export interface GraphDisplayNode {
  readonly identity: string;
  readonly kind: KnowledgeGraphNodeView["kind"] | "tag";
  readonly label: string;
  readonly breadcrumbLabel: string;
  readonly kindLabel: string;
  readonly state: DisplayReferenceState;
  readonly canNavigate: boolean;
  readonly tags: readonly string[];
  readonly createdAtEpochMs?: number;
  readonly groupColor?: TopologyNodeColorToken;
}

const kindLabels = Object.freeze({
  document: "문서",
  unresolved_link: "미해결 링크",
  attachment: "첨부 파일",
  external_link: "외부 링크",
  tag: "태그",
});

const missingLabels = Object.freeze({
  document: "찾을 수 없는 문서",
  unresolved_link: "미해결 링크",
  attachment: "첨부 파일",
  external_link: "외부 링크",
  tag: "태그",
});

export function presentGraphNodes(
  nodes: readonly KnowledgeGraphNodeView[],
): readonly GraphDisplayNode[] {
  return Object.freeze(nodes.map((node) => {
    const available = node.availability === "available";
    const title = node.label?.trim() || missingLabels[node.kind];
    const label = node.kind === "unresolved_link" && title === node.id.trim()
      ? `미해결 링크: ${title}`
      : title;
    return Object.freeze({
      identity: node.id,
      kind: node.kind,
      label,
      breadcrumbLabel: node.breadcrumbLabel?.trim() || "",
      kindLabel: kindLabels[node.kind],
      state: available ? "resolved" : "missing",
      canNavigate: available && node.canNavigate === true,
      tags: Object.freeze([...(node.tags ?? [])]),
      ...(node.createdAtEpochMs === undefined
        ? {}
        : { createdAtEpochMs: node.createdAtEpochMs }),
    });
  }));
}

export function filterGraphDisplayNodes(
  nodes: readonly GraphDisplayNode[],
  query: string,
): readonly GraphDisplayNode[] {
  const parsed = parseTopologySafeQuery(query);
  if (!parsed) return Object.freeze([]);
  if (parsed.kind === "all") return nodes;
  return Object.freeze(nodes.filter((node) => matchesTopologySafeQuery(node, parsed)));
}
