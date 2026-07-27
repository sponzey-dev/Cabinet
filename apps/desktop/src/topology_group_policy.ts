import type {
  DesktopGraphGroupColor,
  DesktopGraphGroupPreference,
} from "./desktop_graph_preference.ts";
import type { GraphDisplayNode } from "./graph_display_presenter.ts";
import { matchesTopologySafeQuery, parseTopologySafeQuery } from "./topology_safe_query.ts";

export interface TopologyNodeGroup {
  readonly groupId: string;
  readonly color: DesktopGraphGroupColor;
}

export function resolveTopologyNodeGroup(
  node: GraphDisplayNode,
  groups: readonly DesktopGraphGroupPreference[],
): TopologyNodeGroup | undefined {
  const ordered = [...groups]
    .filter((group) => group.enabled)
    .sort((left, right) => left.priority - right.priority || left.id.localeCompare(right.id));
  for (const group of ordered) {
    const query = parseTopologySafeQuery(group.query);
    if (query && matchesTopologySafeQuery(node, query)) {
      return Object.freeze({ groupId: group.id, color: group.color });
    }
  }
  return undefined;
}

export function applyTopologyNodeGroups<Node extends GraphDisplayNode>(
  nodes: readonly Node[],
  groups: readonly DesktopGraphGroupPreference[],
): readonly (Node & { readonly groupColor?: DesktopGraphGroupColor })[] {
  return Object.freeze(nodes.map((node) => {
    const group = resolveTopologyNodeGroup(node, groups);
    return group ? Object.freeze({ ...node, groupColor: group.color }) : node;
  }));
}
