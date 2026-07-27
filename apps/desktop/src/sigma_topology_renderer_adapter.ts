import { MultiDirectedGraph } from "graphology";
import type Sigma from "sigma";

import type {
  TopologyRendererAdapter,
  TopologyRendererCamera,
  TopologyRendererEvent,
  TopologyRendererModel,
  TopologyRendererNode,
  TopologyRendererViewport,
} from "./topology_renderer_port.ts";

export interface SigmaTopologyRuntimeNode {
  readonly key: string;
  readonly label: string;
  readonly kind: string;
  readonly x: number;
  readonly y: number;
  readonly size: number;
  readonly color: string;
  readonly highlighted: boolean;
  readonly forceLabel: boolean;
  readonly hidden: boolean;
  readonly zIndex: number;
}

export interface SigmaTopologyRuntimeEdge {
  readonly key: string;
  readonly sourceKey: string;
  readonly targetKey: string;
  readonly kind: string;
  readonly size: number;
  readonly color: string;
  readonly hidden: boolean;
  readonly zIndex: number;
  readonly type: "arrow" | "line";
}

export interface SigmaTopologyRuntimeGraph {
  readonly nodes: readonly SigmaTopologyRuntimeNode[];
  readonly edges: readonly SigmaTopologyRuntimeEdge[];
  readonly labelRenderedSizeThreshold: number;
}

export interface SigmaTopologyRuntimeEvents {
  nodeSelected(key: string): void;
  nodeActivated(key: string): void;
  nodeHovered(key: string): void;
  nodeHoverCleared(key: string): void;
  nodeContextRequested(key: string, point: Readonly<{ readonly x: number; readonly y: number }>): void;
  backgroundActivated(point: Readonly<{ readonly x: number; readonly y: number }>): void;
  nodeDragStarted(key: string, point: Readonly<{ readonly x: number; readonly y: number }>): void;
  nodeDragCompleted(key: string, point: Readonly<{ readonly x: number; readonly y: number }>): void;
  cameraChanged(camera: TopologyRendererCamera): void;
  nodePositionChanged(key: string, position: Readonly<{ readonly x: number; readonly y: number }>): void;
}

export interface SigmaTopologyRuntime {
  update(graph: SigmaTopologyRuntimeGraph): void;
  resize(viewport: TopologyRendererViewport): void;
  focusNode(key: string): void;
  fit(): void;
  setCamera(camera: TopologyRendererCamera): void;
  setNeighborhoodEmphasis?(key?: string): void;
  updateNodePositions?(
    positions: ReadonlyMap<string, Readonly<{ x: number; y: number }>>,
  ): void;
  dispose(): void;
}

export interface SigmaTopologyRuntimeFactory<Host> {
  create(host: Host, graph: SigmaTopologyRuntimeGraph, events: SigmaTopologyRuntimeEvents): Promise<SigmaTopologyRuntime>;
}

export class SigmaTopologyRendererAdapter<Host = HTMLElement> implements TopologyRendererAdapter<Host> {
  private runtime?: SigmaTopologyRuntime;
  private readonly listeners = new Set<(event: TopologyRendererEvent) => void>();
  private readonly factory: SigmaTopologyRuntimeFactory<Host>;
  private mountGeneration = 0;
  private mounting = false;

  constructor(
    factory: SigmaTopologyRuntimeFactory<Host> = new BrowserSigmaTopologyRuntimeFactory() as SigmaTopologyRuntimeFactory<Host>,
  ) {
    this.factory = factory;
  }

  async mount(host: Host, model: TopologyRendererModel): Promise<void> {
    if (this.runtime || this.mounting) throw new Error("TOPOLOGY_RENDERER_ALREADY_MOUNTED");
    const generation = ++this.mountGeneration;
    this.mounting = true;
    const graph = mapTopologyRendererModel(model);
    let runtime: SigmaTopologyRuntime;
    try {
      runtime = await this.factory.create(host, graph, Object.freeze({
        nodeSelected: (key: string) => this.emit(Object.freeze({ type: "NodeSelected", key })),
        nodeActivated: (key: string) => this.emit(Object.freeze({ type: "NodeActivated", key })),
        nodeHovered: (key: string) => this.emit(Object.freeze({ type: "NodeHovered", key })),
        nodeHoverCleared: (key: string) => this.emit(Object.freeze({ type: "NodeHoverCleared", key })),
        nodeContextRequested: (key, point) => this.emit(Object.freeze({
          type: "NodeContextRequested",
          key,
          point: Object.freeze({ ...point }),
        })),
        backgroundActivated: (point) => this.emit(Object.freeze({
          type: "BackgroundActivated",
          point: Object.freeze({ ...point }),
        })),
        nodeDragStarted: (key, point) => this.emit(Object.freeze({
          type: "NodeDragStarted",
          key,
          point: Object.freeze({ ...point }),
        })),
        nodeDragCompleted: (key, point) => this.emit(Object.freeze({
          type: "NodeDragCompleted",
          key,
          point: Object.freeze({ ...point }),
        })),
        cameraChanged: (camera: TopologyRendererCamera) => this.emit(Object.freeze({ type: "CameraChanged", camera: Object.freeze({ ...camera }) })),
        nodePositionChanged: (key, position) => this.emit(Object.freeze({ type: "NodePositionChanged", key, position: Object.freeze({ ...position }) })),
      }));
    } catch {
      if (generation === this.mountGeneration) this.mounting = false;
      throw new Error("TOPOLOGY_RENDERER_INITIALIZATION_FAILED");
    }
    if (generation !== this.mountGeneration) {
      runtime.dispose();
      throw new Error("TOPOLOGY_RENDERER_MOUNT_CANCELLED");
    }
    this.mounting = false;
    this.runtime = runtime;
  }

  update(model: TopologyRendererModel): void {
    this.requireRuntime().update(mapTopologyRendererModel(model));
  }

  resize(viewport: TopologyRendererViewport): void {
    assertViewport(viewport);
    this.requireRuntime().resize(viewport);
  }

  focusNode(key: string): void {
    assertKey(key);
    this.requireRuntime().focusNode(key);
  }

  fit(): void {
    this.requireRuntime().fit();
  }

  setCamera(camera: TopologyRendererCamera): void {
    assertCamera(camera);
    this.requireRuntime().setCamera(camera);
  }

  setNeighborhoodEmphasis(key?: string): void {
    this.requireRuntime().setNeighborhoodEmphasis?.(key);
  }

  updateNodePositions(
    positions: ReadonlyMap<string, Readonly<{ x: number; y: number }>>,
  ): void {
    this.requireRuntime().updateNodePositions?.(positions);
  }

  subscribe(listener: (event: TopologyRendererEvent) => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  dispose(): void {
    this.mountGeneration += 1;
    this.mounting = false;
    const runtime = this.runtime;
    this.listeners.clear();
    if (!runtime) return;
    this.runtime = undefined;
    runtime.dispose();
  }

  private requireRuntime(): SigmaTopologyRuntime {
    if (!this.runtime) throw new Error("TOPOLOGY_RENDERER_NOT_MOUNTED");
    return this.runtime;
  }

  private emit(event: TopologyRendererEvent): void {
    for (const listener of this.listeners) listener(event);
  }
}

export function mapTopologyRendererModel(model: TopologyRendererModel): SigmaTopologyRuntimeGraph {
  const appearance = model.appearance ?? {
    arrows: true,
    labelFadePercent: 100,
    nodeScalePercent: 100,
    linkThicknessPercent: 100,
  };
  const nodeScale = appearance.nodeScalePercent / 100;
  const edgeScale = appearance.linkThicknessPercent / 100;
  const keys = new Set<string>();
  const dimension = Math.max(1, Math.ceil(Math.sqrt(model.nodes.length)));
  const nodes = model.nodes.map((node, index) => {
    assertKey(node.key);
    if (keys.has(node.key)) throw new Error("TOPOLOGY_RENDERER_DUPLICATE_NODE");
    if (!node.title.trim()) throw new Error("TOPOLOGY_RENDERER_LABEL_INVALID");
    keys.add(node.key);
    const column = index % dimension;
    const row = Math.floor(index / dimension);
    const position = node.position ?? Object.freeze({
      x: (column + 0.5) / dimension,
      y: (row + 0.5) / dimension,
    });
    return Object.freeze({
      key: node.key,
      label: node.title,
      kind: node.kind,
      x: position.x,
      y: position.y,
      size: (node.center ? 11 : node.selected ? 9 : node.emphasis === "neighbor" ? 8 : node.kind === "document" ? 7 : 6) * nodeScale,
      color: node.emphasis === "muted"
        ? "#c8ced3"
        : nodeColor(node.kind, node.selected, node.center, node.groupColor),
      highlighted: node.emphasis === "primary" || node.emphasis === "neighbor",
      forceLabel: node.emphasis === "primary" || node.emphasis === "neighbor"
        || node.pinned === true,
      hidden: node.hidden === true,
      zIndex: node.emphasis === "primary" ? 3 : node.emphasis === "neighbor" ? 2 : 1,
    });
  });
  const edgeKeys = new Set<string>();
  const edges = model.edges.map((edge) => {
    assertKey(edge.key);
    if (edgeKeys.has(edge.key)) throw new Error("TOPOLOGY_RENDERER_DUPLICATE_EDGE");
    if (!keys.has(edge.sourceKey) || !keys.has(edge.targetKey)) {
      throw new Error("TOPOLOGY_RENDERER_DANGLING_EDGE");
    }
    edgeKeys.add(edge.key);
    return Object.freeze({
      key: edge.key,
      sourceKey: edge.sourceKey,
      targetKey: edge.targetKey,
      kind: edge.kind,
      size: (edge.emphasis === "primary" ? 2.25 : edge.emphasis === "muted" ? 0.75 : edge.kind === "canvas_relation" ? 2 : 1.25) * edgeScale,
      color: edge.emphasis === "muted" ? "#d6dadd" : edgeColor(edge.kind),
      hidden: edge.hidden === true,
      zIndex: edge.emphasis === "primary" ? 3 : edge.emphasis === "muted" ? 0 : edge.kind === "document_link" ? 2 : 1,
      type: appearance.arrows ? "arrow" as const : "line" as const,
    });
  });
  return Object.freeze({
    nodes: Object.freeze(nodes),
    edges: Object.freeze(edges),
    labelRenderedSizeThreshold: labelRenderedSizeThreshold(appearance.labelFadePercent),
  });
}

class BrowserSigmaTopologyRuntimeFactory implements SigmaTopologyRuntimeFactory<HTMLElement> {
  async create(host: HTMLElement, graph: SigmaTopologyRuntimeGraph, events: SigmaTopologyRuntimeEvents): Promise<SigmaTopologyRuntime> {
    const { default: SigmaConstructor } = await import("sigma");
    return new BrowserSigmaTopologyRuntime(SigmaConstructor, host, graph, events);
  }
}

class BrowserSigmaTopologyRuntime implements SigmaTopologyRuntime {
  private graph = createGraphologyGraph({ nodes: [], edges: [], labelRenderedSizeThreshold: 6 });
  private readonly renderer: Sigma;
  private disposed = false;
  private readonly onClickNode: (payload: { node: string }) => void;
  private readonly onEnterNode: (payload: { node: string }) => void;
  private readonly onLeaveNode: (payload: { node: string }) => void;
  private readonly onRightClickNode: (payload: { node: string; event: { x: number; y: number; preventSigmaDefault(): void } }) => void;
  private readonly onClickStage: (payload: { event: { x: number; y: number } }) => void;
  private readonly onCameraUpdated: (state: { x: number; y: number; ratio: number }) => void;
  private readonly onDownNode: (payload: { node: string; event: { x: number; y: number; preventSigmaDefault(): void } }) => void;
  private readonly onMoveBody: (payload: { event: { x: number; y: number; preventSigmaDefault(): void } }) => void;
  private readonly onUpNode: () => void;
  private readonly onUpStage: () => void;
  private draggedNode?: string;
  private dragOrigin?: Readonly<{ x: number; y: number }>;
  private dragPointer?: Readonly<{ x: number; y: number }>;
  private dragStarted = false;
  private draggedPosition?: Readonly<{ x: number; y: number }>;
  private suppressNextClickNode?: string;
  private transientNodes: readonly string[] = Object.freeze([]);
  private transientEdges: readonly string[] = Object.freeze([]);

  constructor(SigmaConstructor: typeof Sigma, host: HTMLElement, data: SigmaTopologyRuntimeGraph, events: SigmaTopologyRuntimeEvents) {
    this.graph = createGraphologyGraph(data);
    this.renderer = new SigmaConstructor(this.graph, host, {
      allowInvalidContainer: false,
      renderEdgeLabels: false,
      labelRenderedSizeThreshold: data.labelRenderedSizeThreshold,
      zIndex: true,
    });
    this.onClickNode = ({ node }) => {
      if (this.suppressNextClickNode === node) {
        this.suppressNextClickNode = undefined;
        return;
      }
      events.nodeSelected(node);
    };
    this.onEnterNode = ({ node }) => events.nodeHovered(node);
    this.onLeaveNode = ({ node }) => events.nodeHoverCleared(node);
    this.onRightClickNode = ({ node, event }) => {
      event.preventSigmaDefault();
      events.nodeContextRequested(node, Object.freeze({ x: event.x, y: event.y }));
    };
    this.onClickStage = ({ event }) => {
      events.backgroundActivated(Object.freeze({ x: event.x, y: event.y }));
    };
    this.onCameraUpdated = ({ x, y, ratio }) => events.cameraChanged(Object.freeze({ x, y, ratio }));
    this.onDownNode = ({ node, event }) => {
      event.preventSigmaDefault();
      this.suppressNextClickNode = undefined;
      this.draggedNode = node;
      this.dragOrigin = Object.freeze({ x: event.x, y: event.y });
      this.dragPointer = this.dragOrigin;
      this.dragStarted = false;
      this.draggedPosition = undefined;
      this.renderer.getCamera().disable();
    };
    this.onMoveBody = ({ event }) => {
      if (!this.draggedNode) return;
      event.preventSigmaDefault();
      const pointer = Object.freeze({ x: event.x, y: event.y });
      this.dragPointer = pointer;
      if (!this.dragStarted) {
        if (!this.dragOrigin || !hasExceededSigmaDragThreshold(this.dragOrigin, pointer)) return;
        this.dragStarted = true;
        events.nodeDragStarted(this.draggedNode, pointer);
      }
      const position = this.renderer.viewportToGraph({ x: event.x, y: event.y });
      if (!Number.isFinite(position.x) || !Number.isFinite(position.y)) return;
      this.graph.setNodeAttribute(this.draggedNode, "x", position.x);
      this.graph.setNodeAttribute(this.draggedNode, "y", position.y);
      this.draggedPosition = Object.freeze({ x: position.x, y: position.y });
      this.renderer.refresh();
    };
    const finishDrag = () => {
      const key = this.draggedNode;
      const position = this.draggedPosition;
      const pointer = this.dragPointer;
      const completedDrag = this.dragStarted;
      this.draggedNode = undefined;
      this.dragOrigin = undefined;
      this.dragPointer = undefined;
      this.dragStarted = false;
      this.draggedPosition = undefined;
      this.renderer.getCamera().enable();
      if (key && completedDrag) {
        this.suppressNextClickNode = key;
        if (pointer) events.nodeDragCompleted(key, pointer);
        if (position) events.nodePositionChanged(key, position);
      }
    };
    this.onUpNode = finishDrag;
    this.onUpStage = finishDrag;
    this.renderer.on("clickNode", this.onClickNode);
    this.renderer.on("enterNode", this.onEnterNode);
    this.renderer.on("leaveNode", this.onLeaveNode);
    this.renderer.on("rightClickNode", this.onRightClickNode);
    this.renderer.on("clickStage", this.onClickStage);
    this.renderer.on("downNode", this.onDownNode);
    this.renderer.on("moveBody", this.onMoveBody);
    this.renderer.on("upNode", this.onUpNode);
    this.renderer.on("upStage", this.onUpStage);
    this.renderer.getCamera().on("updated", this.onCameraUpdated);
  }

  update(data: SigmaTopologyRuntimeGraph): void {
    this.assertLive();
    this.transientNodes = Object.freeze([]);
    this.transientEdges = Object.freeze([]);
    this.renderer.setSetting("nodeReducer", null);
    this.renderer.setSetting("edgeReducer", null);
    this.graph = createGraphologyGraph(data);
    this.renderer.setSetting("labelRenderedSizeThreshold", data.labelRenderedSizeThreshold);
    this.renderer.setGraph(this.graph);
    this.renderer.refresh();
  }

  resize(_viewport: TopologyRendererViewport): void {
    this.assertLive();
    this.renderer.resize(true);
  }

  focusNode(key: string): void {
    this.assertLive();
    if (!this.graph.hasNode(key)) throw new Error("TOPOLOGY_RENDERER_NODE_NOT_FOUND");
    const position = this.renderer.getNodeDisplayData(key);
    if (!position) throw new Error("TOPOLOGY_RENDERER_NODE_NOT_RENDERED");
    void this.renderer.getCamera().animate({ x: position.x, y: position.y, ratio: Math.min(this.renderer.getCamera().ratio, 0.7) }, { duration: 220 });
  }

  fit(): void {
    this.assertLive();
    void this.renderer.getCamera().animatedReset({ duration: 220 });
  }

  setCamera(camera: TopologyRendererCamera): void {
    this.assertLive();
    this.renderer.getCamera().setState(camera);
  }

  setNeighborhoodEmphasis(key?: string): void {
    this.assertLive();
    const previousNodes = this.transientNodes;
    const previousEdges = this.transientEdges;
    this.transientNodes = Object.freeze([]);
    this.transientEdges = Object.freeze([]);
    if (!key || !this.graph.hasNode(key)) {
      try {
        this.renderer.setSetting("nodeReducer", null);
        this.renderer.setSetting("edgeReducer", null);
      } catch {
        throw new Error("TOPOLOGY_RENDERER_TRANSIENT_CLEAR_FAILED");
      }
      try {
        this.renderer.scheduleRefresh({
          partialGraph: { nodes: [...previousNodes], edges: [...previousEdges] },
          layoutUnchange: true,
        });
      } catch {
        throw new Error("TOPOLOGY_RENDERER_TRANSIENT_REFRESH_FAILED");
      }
      return;
    }
    if (this.graph.order >= 10_000) {
      let nodes: readonly string[];
      let edges: readonly string[];
      try {
        nodes = Object.freeze([key, ...this.graph.neighbors(key)]);
        edges = Object.freeze(this.graph.edges(key));
      } catch {
        throw new Error("TOPOLOGY_RENDERER_TRANSIENT_QUERY_FAILED");
      }
      const nodeSet = new Set(nodes);
      const edgeSet = new Set(edges);
      this.transientNodes = nodes;
      this.transientEdges = edges;
      try {
        this.renderer.setSetting("nodeReducer", (node, data) => nodeSet.has(node)
          ? { ...data, highlighted: true, forceLabel: true, zIndex: node === key ? 3 : 2 }
          : data);
        this.renderer.setSetting("edgeReducer", (edge, data) => edgeSet.has(edge)
          ? { ...data, zIndex: 3 }
          : data);
      } catch {
        throw new Error("TOPOLOGY_RENDERER_TRANSIENT_REDUCER_FAILED");
      }
      try {
        this.renderer.scheduleRefresh({
          partialGraph: {
            nodes: [...new Set([...previousNodes, ...nodes])],
            edges: [...new Set([...previousEdges, ...edges])],
          },
          layoutUnchange: true,
        });
      } catch {
        throw new Error("TOPOLOGY_RENDERER_TRANSIENT_REFRESH_FAILED");
      }
      return;
    }
    const neighbors = new Set(this.graph.neighbors(key));
    const incidentEdges = new Set(this.graph.edges(key));
    this.renderer.setSetting("nodeReducer", (node, data) => {
      if (node === key) {
        return { ...data, highlighted: true, forceLabel: true, zIndex: 3 };
      }
      if (neighbors.has(node)) {
        return { ...data, highlighted: true, forceLabel: true, zIndex: 2 };
      }
      return {
        ...data,
        color: "#c8ced3",
        highlighted: false,
        forceLabel: false,
        zIndex: 1,
      };
    });
    this.renderer.setSetting("edgeReducer", (edge, data) => incidentEdges.has(edge)
      ? { ...data, zIndex: 3 }
      : { ...data, color: "#d6dadd", zIndex: 0 });
    this.renderer.scheduleRefresh({ layoutUnchange: true });
  }

  updateNodePositions(
    positions: ReadonlyMap<string, Readonly<{ x: number; y: number }>>,
  ): void {
    this.assertLive();
    const keys: string[] = [];
    for (const [key, position] of positions) {
      if (!this.graph.hasNode(key)) continue;
      this.graph.setNodeAttribute(key, "x", position.x);
      this.graph.setNodeAttribute(key, "y", position.y);
      keys.push(key);
    }
    this.renderer.refresh({
      partialGraph: { nodes: keys },
      schedule: true,
      skipIndexation: false,
    });
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.renderer.off("clickNode", this.onClickNode);
    this.renderer.off("enterNode", this.onEnterNode);
    this.renderer.off("leaveNode", this.onLeaveNode);
    this.renderer.off("rightClickNode", this.onRightClickNode);
    this.renderer.off("clickStage", this.onClickStage);
    this.renderer.off("downNode", this.onDownNode);
    this.renderer.off("moveBody", this.onMoveBody);
    this.renderer.off("upNode", this.onUpNode);
    this.renderer.off("upStage", this.onUpStage);
    this.draggedNode = undefined;
    this.dragOrigin = undefined;
    this.dragPointer = undefined;
    this.dragStarted = false;
    this.draggedPosition = undefined;
    this.suppressNextClickNode = undefined;
    this.transientNodes = Object.freeze([]);
    this.transientEdges = Object.freeze([]);
    this.renderer.getCamera().enable();
    this.renderer.getCamera().off("updated", this.onCameraUpdated);
    this.renderer.kill();
  }

  private assertLive(): void {
    if (this.disposed) throw new Error("TOPOLOGY_RENDERER_DISPOSED");
  }
}

export function hasExceededSigmaDragThreshold(
  origin: Readonly<{ readonly x: number; readonly y: number }>,
  point: Readonly<{ readonly x: number; readonly y: number }>,
  threshold = 6,
): boolean {
  return Number.isFinite(threshold)
    && threshold > 0
    && Math.hypot(point.x - origin.x, point.y - origin.y) >= threshold;
}

export function labelRenderedSizeThreshold(labelFadePercent: number): number {
  const bounded = Number.isFinite(labelFadePercent)
    ? Math.min(200, Math.max(0, labelFadePercent))
    : 100;
  return bounded * 0.06;
}

function createGraphologyGraph(data: SigmaTopologyRuntimeGraph): MultiDirectedGraph {
  const graph = new MultiDirectedGraph();
  for (const node of data.nodes) {
    graph.addNode(node.key, {
      label: node.label,
      kind: node.kind,
      x: node.x,
      y: node.y,
      size: node.size,
      color: node.color,
      highlighted: node.highlighted,
      forceLabel: node.forceLabel,
      hidden: node.hidden,
      zIndex: node.zIndex,
    });
  }
  for (const edge of data.edges) {
    graph.addDirectedEdgeWithKey(edge.key, edge.sourceKey, edge.targetKey, {
      kind: edge.kind,
      size: edge.size,
      color: edge.color,
      hidden: edge.hidden,
      zIndex: edge.zIndex,
      type: edge.type,
    });
  }
  return graph;
}

function nodeColor(
  kind: string,
  selected: boolean,
  center: boolean,
  groupColor?: TopologyRendererNode["groupColor"],
): string {
  if (center) return "#146c5d";
  if (selected) return "#2b8172";
  if (groupColor) return GROUP_COLOR_PALETTE[groupColor];
  if (kind === "attachment") return "#b07635";
  if (kind === "unresolved_link") return "#a85a62";
  if (kind === "external_link") return "#637083";
  if (kind === "tag") return "#5f7f88";
  return "#5b6877";
}

const GROUP_COLOR_PALETTE = Object.freeze({
  teal: "#2f8f83",
  blue: "#4b6fae",
  amber: "#b07a2f",
  rose: "#a85a62",
  gray: "#6f7782",
  violet: "#7563a8",
});

function edgeColor(kind: string): string {
  if (kind === "attachment_reference") return "#b99467";
  if (kind === "external_reference") return "#9aa4b1";
  if (kind === "canvas_relation") return "#7297a0";
  if (kind === "tag_relation") return "#8aa8ad";
  return "#81908d";
}

function assertKey(key: string): void {
  if (!key.trim()) throw new Error("TOPOLOGY_RENDERER_KEY_INVALID");
}

function assertViewport(viewport: TopologyRendererViewport): void {
  if (viewport.width <= 0 || viewport.height <= 0 || viewport.pixelRatio <= 0) {
    throw new Error("TOPOLOGY_RENDERER_VIEWPORT_INVALID");
  }
}

function assertCamera(camera: TopologyRendererCamera): void {
  if (![camera.x, camera.y, camera.ratio].every(Number.isFinite) || camera.ratio <= 0) {
    throw new Error("TOPOLOGY_RENDERER_CAMERA_INVALID");
  }
}
