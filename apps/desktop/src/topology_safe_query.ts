import type { GraphDisplayNode } from "./graph_display_presenter.ts";
import { isSafeGraphTagList } from "./graph_tag_contract.ts";

export type TopologySafeQuery =
  | Readonly<{ readonly kind: "all" }>
  | Readonly<{ readonly kind: "text"; readonly text: string }>
  | Readonly<{ readonly kind: "tag"; readonly tag: string }>;

export function parseTopologySafeQuery(query: string): TopologySafeQuery | undefined {
  const trimmed = query.trim();
  if (!trimmed) return Object.freeze({ kind: "all" });
  if (trimmed.length > 256 || [...trimmed].some((character) => character < " ")) return undefined;
  if (trimmed.toLowerCase().startsWith("tag:")) {
    const tag = trimmed.slice(4).trim().toLowerCase();
    return isSafeGraphTagList([tag]) ? Object.freeze({ kind: "tag", tag }) : undefined;
  }
  return Object.freeze({ kind: "text", text: trimmed.toLocaleLowerCase("ko-KR") });
}

export function matchesTopologySafeQuery(
  node: GraphDisplayNode,
  query: TopologySafeQuery,
): boolean {
  if (query.kind === "all") return true;
  if (query.kind === "tag") {
    return node.tags.some((tag) => tag === query.tag || tag.startsWith(`${query.tag}/`));
  }
  return `${node.label} ${node.kindLabel} ${node.breadcrumbLabel} ${node.tags.join(" ")}`
    .toLocaleLowerCase("ko-KR")
    .includes(query.text);
}
