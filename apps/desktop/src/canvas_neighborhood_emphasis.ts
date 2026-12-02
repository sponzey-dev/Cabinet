interface CanvasEmphasisItem {
  readonly classList: {
    toggle(name: string, force: boolean): unknown;
  };
  getAttribute(name: string): string | null;
}

export interface CanvasNeighborhoodHost {
  querySelectorAll(selector: string): ArrayLike<CanvasEmphasisItem>;
}

export function applyCanvasNeighborhoodEmphasis(
  host: CanvasNeighborhoodHost,
  nodeId: string,
  active: boolean,
): void {
  const cards = Array.from(host.querySelectorAll("[data-canvas-node-id]"));
  const edges = Array.from(host.querySelectorAll("[data-canvas-source-node-id]"));
  const neighbors = new Set<string>([nodeId]);
  if (active) {
    for (const edge of edges) {
      const source = edge.getAttribute("data-canvas-source-node-id");
      const target = edge.getAttribute("data-canvas-target-node-id");
      if (source === nodeId && target) neighbors.add(target);
      if (target === nodeId && source) neighbors.add(source);
    }
  }
  for (const card of cards) {
    const related = active && neighbors.has(card.getAttribute("data-canvas-node-id") ?? "");
    card.classList.toggle("interaction-emphasized", related);
    card.classList.toggle("interaction-muted", active && !related);
  }
  for (const edge of edges) {
    const source = edge.getAttribute("data-canvas-source-node-id");
    const target = edge.getAttribute("data-canvas-target-node-id");
    const related = active && (source === nodeId || target === nodeId);
    edge.classList.toggle("interaction-emphasized", related);
    edge.classList.toggle("interaction-muted", active && !related);
  }
}
