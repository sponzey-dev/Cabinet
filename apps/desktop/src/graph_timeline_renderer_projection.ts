import type { GraphTimelineVisibility } from "./graph_timeline_controller.ts";
import type { TopologyRendererModel } from "./topology_renderer_port.ts";

export function applyGraphTimelineRendererVisibility(
  model: TopologyRendererModel,
  visibility: GraphTimelineVisibility,
): TopologyRendererModel {
  const nodeKeys = new Set(model.nodes.map((node) => node.key));
  const edgeKeys = new Set(model.edges.map((edge) => edge.key));
  const visibleNodeKeys = validatedKeys(
    visibility.visibleNodeKeys,
    nodeKeys,
    "GRAPH_TIMELINE_VISIBLE_NODE_UNKNOWN",
  );
  const visibleEdgeKeys = validatedKeys(
    visibility.visibleEdgeKeys,
    edgeKeys,
    "GRAPH_TIMELINE_VISIBLE_EDGE_UNKNOWN",
  );
  for (const edge of model.edges) {
    if (
      visibleEdgeKeys.has(edge.key)
      && (!visibleNodeKeys.has(edge.sourceKey) || !visibleNodeKeys.has(edge.targetKey))
    ) {
      throw new Error("GRAPH_TIMELINE_VISIBLE_EDGE_ENDPOINT_HIDDEN");
    }
  }
  const renderedNodeKeys = new Set(visibleNodeKeys);
  const renderedEdgeKeys = new Set(visibleEdgeKeys);
  const nodesByKey = new Map(model.nodes.map(node => [node.key, node]));
  for (const edge of model.edges) {
    if (
      edge.kind === "tag_relation"
      && visibleNodeKeys.has(edge.sourceKey)
      && nodesByKey.get(edge.sourceKey)?.kind === "document"
      && nodesByKey.get(edge.targetKey)?.kind === "tag"
    ) {
      renderedNodeKeys.add(edge.targetKey);
      renderedEdgeKeys.add(edge.key);
    }
  }
  return Object.freeze({
    ...model,
    nodes: Object.freeze(model.nodes.map((node) => Object.freeze({
      ...node,
      hidden: !renderedNodeKeys.has(node.key),
    }))),
    edges: Object.freeze(model.edges.map((edge) => Object.freeze({
      ...edge,
      hidden: !renderedEdgeKeys.has(edge.key),
    }))),
  });
}

function validatedKeys(
  keys: readonly string[],
  available: ReadonlySet<string>,
  errorCode: string,
): ReadonlySet<string> {
  const result = new Set<string>();
  for (const key of keys) {
    if (!available.has(key) || result.has(key)) throw new Error(errorCode);
    result.add(key);
  }
  return result;
}
