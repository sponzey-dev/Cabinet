import type {
  TopologyLayoutAdapter,
  TopologyRendererAdapter,
  TopologyRendererEvent,
  TopologyRendererModel,
  TopologyRendererCamera,
  TopologyRendererViewport,
  TopologyLayoutForces,
  TopologyNodeColorToken,
} from "./topology_renderer_port.ts";
import {
  createIdleNodeViewerInteractionState,
  transitionNodeViewerInteraction,
  type NodeViewerInteractionDecision,
  type NodeViewerInteractionState,
} from "./node_viewer_interaction_policy.ts";
import {
  createTopologyViewerCapability,
  type TopologyViewerCapability,
} from "./topology_viewer_contract.ts";

export interface TopologyDisplayNodeInput {
  readonly identity: string;
  readonly kind: "document" | "unresolved_link" | "attachment" | "external_link" | "tag";
  readonly label: string;
  readonly canNavigate: boolean;
  readonly groupColor?: TopologyNodeColorToken;
}

export interface TopologyDisplayEdgeInput {
  readonly id: string;
  readonly sourceId: string;
  readonly targetId: string;
  readonly kind: "document_link" | "attachment_reference" | "external_reference" | "canvas_relation" | "tag_relation";
}

export interface TopologyVisualCallbacks {
  onNodeSelected(key: string): void;
  onNodeActivated(key: string): void;
  onNodeContextRequested?(key: string, point: Readonly<{ readonly x: number; readonly y: number }>): void;
  onBackgroundActivated?(): void;
  onFailure(errorCode: string): void;
  onInitialLayoutSettled?(): void;
  onLayoutPaused?(paused: boolean): void;
  onCameraChanged?(camera: TopologyRendererCamera): void;
}

const LAYOUT_POLICY = Object.freeze({
  seed: 2_026_071_8,
  iterationLimit: 80,
  timeoutMs: 800,
});

export class TopologyVisualOrchestrator<Host = unknown> {
  private readonly renderer: TopologyRendererAdapter<Host>;
  private readonly layout: TopologyLayoutAdapter;
  private readonly callbacks: TopologyVisualCallbacks;
  private unsubscribe?: () => void;
  private model?: TopologyRendererModel;
  private baseModel?: TopologyRendererModel;
  private interactionState: NodeViewerInteractionState = createIdleNodeViewerInteractionState();
  private readonly capability: TopologyViewerCapability;
  private generation = 0;
  private mounted = false;
  private disposed = false;
  private initialLayoutSettled = false;
  private layoutMode: "Running" | "Paused" | "Disposed" = "Running";
  private currentCamera: TopologyRendererCamera = Object.freeze({ x: 0.5, y: 0.5, ratio: 1 });
  private layoutTopology?: Readonly<{
    nodes: readonly Readonly<{ key: string }>[];
    edges: readonly Readonly<{ sourceKey: string; targetKey: string }>[];
  }>;

  constructor(
    renderer: TopologyRendererAdapter<Host>,
    layout: TopologyLayoutAdapter,
    callbacks: TopologyVisualCallbacks,
    capability: TopologyViewerCapability = createTopologyViewerCapability("global"),
  ) {
    this.renderer = renderer;
    this.layout = layout;
    this.callbacks = callbacks;
    this.capability = capability;
  }

  async mount(
    host: Host,
    model: TopologyRendererModel,
    reducedMotion: boolean,
    initialCamera?: TopologyRendererCamera,
    initiallyPaused = false,
  ): Promise<void> {
    if (this.disposed) throw new Error("TOPOLOGY_VISUAL_DISPOSED");
    if (this.mounted) throw new Error("TOPOLOGY_VISUAL_ALREADY_MOUNTED");
    this.unsubscribe = this.renderer.subscribe((event) => this.handleEvent(event));
    try {
      await this.renderer.mount(host, model);
    } catch {
      this.unsubscribe?.();
      this.unsubscribe = undefined;
      this.callbacks.onFailure("GRAPH_RENDERER_INITIALIZATION_FAILED");
      throw new Error("GRAPH_RENDERER_INITIALIZATION_FAILED");
    }
    this.mounted = true;
    this.model = model;
    this.baseModel = model;
    if (initialCamera && validCamera(initialCamera)) {
      this.currentCamera = Object.freeze({ ...initialCamera });
      this.renderer.setCamera(initialCamera);
    }
    if (initiallyPaused) {
      this.layoutMode = "Paused";
      this.callbacks.onLayoutPaused?.(true);
      this.markInitialLayoutSettled();
      return;
    }
    this.startLayout(model, reducedMotion);
  }

  update(model: TopologyRendererModel, reducedMotion: boolean): void {
    this.assertMounted();
    const previous = this.baseModel;
    const topologyChanged = !previous || !hasSameTopology(previous, model);
    if (topologyChanged) this.layoutTopology = undefined;
    const positionedModel = previous ? preserveNodePositions(model, previous) : model;
    this.baseModel = positionedModel;
    this.model = applyInteractionEmphasis(positionedModel, this.interactionState);
    this.renderer.update(this.model);
    if (topologyChanged) this.startLayout(positionedModel, reducedMotion);
  }

  applyForces(forces: TopologyLayoutForces, reducedMotion: boolean): void {
    this.assertMounted();
    if (!this.baseModel || !validForces(forces)) return;
    this.baseModel = Object.freeze({ ...this.baseModel, forces: Object.freeze({ ...forces }) });
    this.model = applyInteractionEmphasis(this.baseModel, this.interactionState);
    this.startLayout(this.baseModel, reducedMotion);
  }

  resize(viewport: TopologyRendererViewport): void {
    this.assertMounted();
    this.renderer.resize(viewport);
  }

  setZoomPercent(zoomPercent: number): void {
    this.assertMounted();
    if (!Number.isFinite(zoomPercent) || zoomPercent < 50 || zoomPercent > 200) {
      throw new Error("TOPOLOGY_VISUAL_ZOOM_INVALID");
    }
    this.currentCamera = Object.freeze({ ...this.currentCamera, ratio: 100 / zoomPercent });
    this.renderer.setCamera(this.currentCamera);
  }

  panBy(delta: Readonly<{ readonly x: number; readonly y: number }>): void {
    this.assertMounted();
    if (!Number.isFinite(delta.x) || !Number.isFinite(delta.y)) return;
    this.currentCamera = Object.freeze({
      ...this.currentCamera,
      x: clamp(this.currentCamera.x + delta.x, 0, 1),
      y: clamp(this.currentCamera.y + delta.y, 0, 1),
    });
    this.renderer.setCamera(this.currentCamera);
  }

  clearTransientInteraction(): void {
    this.assertMounted();
    this.handleTransientInteraction({
      type: "BackgroundActivated",
      point: Object.freeze({ x: 0, y: 0 }),
    });
  }

  fit(): void {
    this.assertMounted();
    this.renderer.fit();
  }

  pauseLayout(): void {
    this.assertMounted();
    if (this.layoutMode === "Paused") return;
    const activeGeneration = this.generation;
    this.layoutMode = "Paused";
    this.callbacks.onLayoutPaused?.(true);
    this.generation += 1;
    this.layout.cancel(activeGeneration);
  }

  resumeLayout(reducedMotion: boolean): void {
    this.assertMounted();
    if (this.layoutMode === "Running") return;
    this.layoutMode = "Running";
    this.callbacks.onLayoutPaused?.(false);
    if (this.model) this.startLayout(this.model, reducedMotion);
  }

  resetLayout(reducedMotion: boolean): void {
    this.assertMounted();
    const activeGeneration = this.generation;
    this.generation += 1;
    this.layout.cancel(activeGeneration);
    this.layoutMode = "Running";
    this.callbacks.onLayoutPaused?.(false);
    const resetModel = Object.freeze({
      ...this.model!,
      nodes: Object.freeze(this.model!.nodes.map((node) => {
        const { position: _position, pinned: _pinned, ...resetNode } = node;
        return Object.freeze(resetNode);
      })),
    });
    this.model = resetModel;
    this.baseModel = resetModel;
    this.renderer.update(resetModel);
    this.startLayout(resetModel, reducedMotion);
    this.renderer.fit();
  }

  isLayoutPaused(): boolean {
    return this.layoutMode === "Paused";
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.layoutMode = "Disposed";
    this.generation += 1;
    this.unsubscribe?.();
    this.unsubscribe = undefined;
    this.layout.dispose();
    this.renderer.dispose();
    this.model = undefined;
    this.baseModel = undefined;
    this.layoutTopology = undefined;
    this.interactionState = transitionNodeViewerInteraction(
      this.interactionState,
      { type: "ViewerDisposed" },
      this.capability,
    ).state;
    this.mounted = false;
  }

  private startLayout(model: TopologyRendererModel, reducedMotion: boolean): void {
    if (this.layoutMode !== "Running") return;
    const generation = ++this.generation;
    const topology = this.layoutTopology ?? Object.freeze({
      nodes: Object.freeze(model.nodes.map((node) => Object.freeze({ key: node.key }))),
      edges: Object.freeze(model.edges.map((edge) => Object.freeze({
        sourceKey: edge.sourceKey,
        targetKey: edge.targetKey,
      }))),
    });
    this.layoutTopology = topology;
    void this.layout.layout(Object.freeze({
      generation,
      nodes: topology.nodes,
      edges: topology.edges,
      seed: LAYOUT_POLICY.seed,
      reducedMotion,
      iterationLimit: LAYOUT_POLICY.iterationLimit,
      timeoutMs: LAYOUT_POLICY.timeoutMs,
      forces: model.forces,
    })).then((result) => {
      const currentModel = this.baseModel;
      if (
        this.disposed
        || !this.mounted
        || result.generation !== this.generation
        || !currentModel
        || !hasSameTopology(currentModel, model)
      ) return;
      const positioned = Object.freeze({
        ...currentModel,
        nodes: Object.freeze(currentModel.nodes.map((node) => Object.freeze({
          ...node,
          position: node.pinned && node.position ? node.position : result.positions.get(node.key),
        }))),
      });
      this.baseModel = positioned;
      this.model = applyInteractionEmphasis(positioned, this.interactionState);
      if (this.renderer.updateNodePositions) {
        this.renderer.updateNodePositions(new Map(positioned.nodes.flatMap((node) =>
          node.position ? [[node.key, node.position] as const] : [])));
      } else {
        this.renderer.update(this.model);
      }
      this.markInitialLayoutSettled();
    }).catch((error: unknown) => {
      if (this.disposed || generation !== this.generation) return;
      const code = error instanceof Error && /^TOPOLOGY_LAYOUT_[A-Z_]+$/.test(error.message)
        ? error.message
        : "GRAPH_LAYOUT_FAILED";
      if (!["TOPOLOGY_LAYOUT_REPLACED", "TOPOLOGY_LAYOUT_CANCELLED", "TOPOLOGY_LAYOUT_DISPOSED"].includes(code)) {
        this.callbacks.onFailure(code);
      }
    });
  }

  private handleEvent(event: TopologyRendererEvent): void {
    if (this.disposed) return;
    if (
      event.type === "NodeHovered"
      || event.type === "NodeHoverCleared"
      || event.type === "NodeContextRequested"
      || event.type === "BackgroundActivated"
    ) {
      this.handleTransientInteraction(event);
      return;
    }
    if (event.type === "NodeSelected") {
      this.handleNodeClick(event.key);
      return;
    }
    if (event.type === "NodeActivated") this.callbacks.onNodeActivated(event.key);
    if (event.type === "CameraChanged" && validCamera(event.camera)) {
      this.currentCamera = Object.freeze({ ...event.camera });
      this.callbacks.onCameraChanged?.(event.camera);
    }
    if (event.type === "NodePositionChanged") {
      if (!Number.isFinite(event.position.x) || !Number.isFinite(event.position.y)) return;
      const model = this.baseModel;
      if (!model || !model.nodes.some((node) => node.key === event.key)) return;
      this.pauseLayout();
      const pinned = Object.freeze({
        ...model,
        nodes: Object.freeze(model.nodes.map((node) => node.key === event.key
          ? Object.freeze({ ...node, position: event.position, pinned: true })
          : node)),
      });
      this.baseModel = pinned;
      this.model = applyInteractionEmphasis(pinned, this.interactionState);
      this.renderer.update(this.model);
    }
  }

  private handleNodeClick(key: string): void {
    const node = this.baseModel?.nodes.find((candidate) => candidate.key === key);
    if (!node) return;
    const decision = transitionNodeViewerInteraction(
      this.interactionState,
      {
        type: "ClickRequested",
        node: Object.freeze({
          key: node.key,
          canNavigate: node.canNavigate,
          canOpenContext: true,
          canDrag: this.capability.dragBehavior !== "none",
        }),
      },
      this.capability,
    );
    this.interactionState = decision.state;
    if (decision.selection) this.callbacks.onNodeSelected(decision.selection.key);
    if (decision.activation) this.callbacks.onNodeActivated(decision.activation.key);
  }

  private handleTransientInteraction(
    event: Extract<TopologyRendererEvent,
      { readonly type: "NodeHovered" | "NodeHoverCleared" | "NodeContextRequested" | "BackgroundActivated" }>,
  ): void {
    const model = this.baseModel;
    if (!model) return;
    let decision: NodeViewerInteractionDecision;
    if (event.type === "BackgroundActivated") {
      decision = transitionNodeViewerInteraction(
        this.interactionState,
        { type: "BackgroundActivated" },
        this.capability,
      );
    } else {
      const node = model.nodes.find((candidate) => candidate.key === event.key);
      if (!node) return;
      const nodeCapability = Object.freeze({
        key: node.key,
        canNavigate: node.canNavigate,
        canOpenContext: true,
        canDrag: this.capability.dragBehavior !== "none",
      });
      decision = transitionNodeViewerInteraction(
        this.interactionState,
        event.type === "NodeHovered"
          ? { type: "PointerEntered", node: nodeCapability }
          : event.type === "NodeHoverCleared"
            ? { type: "PointerLeft", key: event.key }
            : { type: "ContextRequested", node: nodeCapability, point: event.point },
        this.capability,
      );
    }
    this.interactionState = decision.state;
    if (decision.emphasis) {
      if (this.renderer.setNeighborhoodEmphasis) {
        this.renderer.setNeighborhoodEmphasis(
          decision.emphasis.type === "Clear" ? undefined : decision.emphasis.key,
        );
        this.model = model;
      } else {
        this.model = decision.emphasis.type === "Clear"
          ? model
          : emphasizeNeighborhood(model, decision.emphasis.key);
        this.renderer.update(this.model);
      }
    }
    if (decision.contextMenu?.type === "Open") {
      this.callbacks.onNodeContextRequested?.(decision.contextMenu.key, decision.contextMenu.point);
    }
    if (event.type === "BackgroundActivated") this.callbacks.onBackgroundActivated?.();
  }

  private assertMounted(): void {
    if (this.disposed) throw new Error("TOPOLOGY_VISUAL_DISPOSED");
    if (!this.mounted) throw new Error("TOPOLOGY_VISUAL_NOT_MOUNTED");
  }

  private markInitialLayoutSettled(): void {
    if (this.initialLayoutSettled) return;
    this.initialLayoutSettled = true;
    this.callbacks.onInitialLayoutSettled?.();
  }
}

function validCamera(camera: TopologyRendererCamera): boolean {
  return [camera.x, camera.y, camera.ratio].every(Number.isFinite) && camera.ratio > 0;
}

function validForces(forces: TopologyLayoutForces): boolean {
  return Object.values(forces).every((value) => Number.isFinite(value) && value >= 0 && value <= 300);
}

function clamp(value: number, minimum: number, maximum: number): number {
  return Math.min(maximum, Math.max(minimum, value));
}

function hasSameTopology(left: TopologyRendererModel, right: TopologyRendererModel): boolean {
  if (left.nodes.length !== right.nodes.length || left.edges.length !== right.edges.length) return false;
  const leftNodeKeys = new Set(left.nodes.map((node) => node.key));
  if (right.nodes.some((node) => !leftNodeKeys.has(node.key))) return false;
  const leftEdges = new Map(left.edges.map((edge) => [
    edge.key,
    Object.freeze({ sourceKey: edge.sourceKey, targetKey: edge.targetKey }),
  ]));
  return right.edges.every((edge) => {
    const previous = leftEdges.get(edge.key);
    return previous?.sourceKey === edge.sourceKey && previous.targetKey === edge.targetKey;
  });
}

function preserveNodePositions(
  model: TopologyRendererModel,
  previous: TopologyRendererModel,
): TopologyRendererModel {
  const previousNodes = new Map(previous.nodes.map((node) => [node.key, node]));
  return Object.freeze({
    ...model,
    nodes: Object.freeze(model.nodes.map((node) => {
      const previousNode = previousNodes.get(node.key);
      if (!previousNode) return node;
      const position = node.position ?? previousNode.position;
      const pinned = node.pinned ?? previousNode.pinned;
      if (position === node.position && pinned === node.pinned) return node;
      return Object.freeze({ ...node, position, pinned });
    })),
  });
}

function applyInteractionEmphasis(
  model: TopologyRendererModel,
  state: NodeViewerInteractionState,
): TopologyRendererModel {
  return state.phase === "Hovered" || state.phase === "Focused"
    ? emphasizeNeighborhood(model, state.key)
    : model;
}

function emphasizeNeighborhood(
  model: TopologyRendererModel,
  key: string,
): TopologyRendererModel {
  const nodeKeys = new Set(model.nodes.map((node) => node.key));
  if (!nodeKeys.has(key)) return model;
  const neighbors = new Set<string>();
  for (const edge of model.edges) {
    if (edge.sourceKey === key) neighbors.add(edge.targetKey);
    if (edge.targetKey === key) neighbors.add(edge.sourceKey);
  }
  return Object.freeze({
    nodes: Object.freeze(model.nodes.map((node) => Object.freeze({
      ...node,
      emphasis: node.key === key ? "primary" : neighbors.has(node.key) ? "neighbor" : "muted",
    }))),
    edges: Object.freeze(model.edges.map((edge) => Object.freeze({
      ...edge,
      emphasis: edge.sourceKey === key || edge.targetKey === key ? "primary" : "muted",
    }))),
  });
}

export function createTopologyRendererModel(
  nodes: readonly TopologyDisplayNodeInput[],
  edges: readonly TopologyDisplayEdgeInput[],
  selectedNodeId?: string,
  centerNodeId?: string,
): TopologyRendererModel {
  for (const node of nodes) assertSafeTopologyLabel(node);
  const focusNodeId = selectedNodeId ?? centerNodeId;
  const neighbors = new Set<string>();
  if (focusNodeId) {
    for (const edge of edges) {
      if (edge.sourceId === focusNodeId) neighbors.add(edge.targetId);
      if (edge.targetId === focusNodeId) neighbors.add(edge.sourceId);
    }
  }
  return Object.freeze({
    nodes: Object.freeze(nodes.map((node) => Object.freeze({
      key: node.identity,
      title: node.label,
      kind: node.kind,
      selected: node.identity === selectedNodeId,
      center: node.identity === centerNodeId,
      canNavigate: node.canNavigate,
      groupColor: node.groupColor,
      emphasis: !focusNodeId
        ? "normal"
        : node.identity === focusNodeId
          ? "primary"
          : neighbors.has(node.identity) ? "neighbor" : "muted",
    }))),
    edges: Object.freeze(edges.map((edge) => Object.freeze({
      key: edge.id,
      sourceKey: edge.sourceId,
      targetKey: edge.targetId,
      kind: edge.kind,
      emphasis: !focusNodeId
        ? "normal"
        : edge.sourceId === focusNodeId || edge.targetId === focusNodeId ? "primary" : "muted",
    }))),
  });
}

function assertSafeTopologyLabel(node: TopologyDisplayNodeInput): void {
  const label = node.label.trim();
  if (!label || label === node.identity.trim()) {
    throw new Error("TOPOLOGY_VISIBLE_LABEL_INVALID");
  }
}
