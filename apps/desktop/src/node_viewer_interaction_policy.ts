import {
  validateTopologyViewerCapability,
  type TopologyViewerCapability,
} from "./topology_viewer_contract.ts";

export interface NodeViewerPoint {
  readonly x: number;
  readonly y: number;
}

export interface NodeViewerNodeCapability {
  readonly key: string;
  readonly canNavigate: boolean;
  readonly canOpenContext: boolean;
  readonly canDrag: boolean;
}

export type NodeViewerInteractionState =
  | { readonly phase: "Idle" }
  | { readonly phase: "Hovered"; readonly key: string }
  | { readonly phase: "Focused"; readonly key: string }
  | {
      readonly phase: "Pressed";
      readonly node: NodeViewerNodeCapability;
      readonly origin: NodeViewerPoint;
    }
  | { readonly phase: "Dragging"; readonly key: string }
  | { readonly phase: "ContextOpen"; readonly key: string }
  | { readonly phase: "Navigating"; readonly key: string }
  | { readonly phase: "Disposed" };

export type NodeViewerInteractionEvent =
  | { readonly type: "PointerEntered"; readonly node: NodeViewerNodeCapability }
  | { readonly type: "PointerLeft"; readonly key: string }
  | { readonly type: "FocusEntered"; readonly node: NodeViewerNodeCapability }
  | { readonly type: "FocusLeft"; readonly key: string }
  | { readonly type: "PointerPressed"; readonly node: NodeViewerNodeCapability; readonly point: NodeViewerPoint }
  | { readonly type: "PointerMoved"; readonly point: NodeViewerPoint }
  | { readonly type: "PointerReleased"; readonly key: string; readonly point: NodeViewerPoint }
  | { readonly type: "ClickRequested"; readonly node: NodeViewerNodeCapability }
  | { readonly type: "ActivateRequested"; readonly node: NodeViewerNodeCapability }
  | { readonly type: "ContextRequested"; readonly node: NodeViewerNodeCapability; readonly point: NodeViewerPoint }
  | { readonly type: "BackgroundActivated" }
  | { readonly type: "ViewerDisposed" };

export interface NodeViewerInteractionDecision {
  readonly state: NodeViewerInteractionState;
  readonly emphasis?:
    | { readonly type: "EmphasizeNeighborhood"; readonly key: string }
    | { readonly type: "Clear" };
  readonly selection?: { readonly key: string };
  readonly activation?: { readonly key: string };
  readonly contextMenu?:
    | { readonly type: "Open"; readonly key: string; readonly point: NodeViewerPoint }
    | { readonly type: "Close" };
  readonly drag?:
    | { readonly type: "Start"; readonly key: string; readonly point: NodeViewerPoint }
    | { readonly type: "Complete"; readonly key: string; readonly point: NodeViewerPoint };
}

const IDLE_STATE: NodeViewerInteractionState = Object.freeze({ phase: "Idle" });
const DISPOSED_STATE: NodeViewerInteractionState = Object.freeze({ phase: "Disposed" });
const DEFAULT_DRAG_THRESHOLD = 6;

export function createIdleNodeViewerInteractionState(): NodeViewerInteractionState {
  return IDLE_STATE;
}

export function transitionNodeViewerInteraction(
  state: NodeViewerInteractionState,
  event: NodeViewerInteractionEvent,
  capability: TopologyViewerCapability,
  dragThreshold = DEFAULT_DRAG_THRESHOLD,
): NodeViewerInteractionDecision {
  if (state.phase === "Disposed") return decision(DISPOSED_STATE);
  if (!validateTopologyViewerCapability(capability) || !validThreshold(dragThreshold)) {
    return decision(IDLE_STATE);
  }
  if (event.type === "ViewerDisposed") return decision(DISPOSED_STATE, { contextMenu: { type: "Close" } });
  if (event.type === "PointerEntered") {
    return decision(
      Object.freeze({ phase: "Hovered", key: event.node.key }),
      { emphasis: Object.freeze({ type: "EmphasizeNeighborhood", key: event.node.key }) },
    );
  }
  if (event.type === "FocusEntered") {
    return decision(
      Object.freeze({ phase: "Focused", key: event.node.key }),
      { emphasis: Object.freeze({ type: "EmphasizeNeighborhood", key: event.node.key }) },
    );
  }
  if (event.type === "PointerLeft" || event.type === "FocusLeft") {
    return (state.phase === "Hovered" || state.phase === "Focused") && state.key === event.key
      ? decision(IDLE_STATE, { emphasis: Object.freeze({ type: "Clear" }) })
      : decision(state);
  }
  if (event.type === "PointerPressed") {
    return decision(Object.freeze({
      phase: "Pressed",
      node: Object.freeze({ ...event.node }),
      origin: point(event.point),
    }));
  }
  if (event.type === "PointerMoved") {
    if (state.phase !== "Pressed" || distance(state.origin, event.point) < dragThreshold) {
      return decision(state);
    }
    if (!state.node.canDrag || capability.dragBehavior === "none") return decision(IDLE_STATE);
    return decision(
      Object.freeze({ phase: "Dragging", key: state.node.key }),
      { drag: Object.freeze({ type: "Start", key: state.node.key, point: point(event.point) }) },
    );
  }
  if (event.type === "PointerReleased") {
    if (state.phase === "Dragging") {
      return state.key === event.key
        ? decision(IDLE_STATE, {
            drag: Object.freeze({ type: "Complete", key: state.key, point: point(event.point) }),
          })
        : decision(IDLE_STATE);
    }
    if (
      state.phase !== "Pressed"
      || state.node.key !== event.key
      || distance(state.origin, event.point) >= dragThreshold
    ) return decision(IDLE_STATE);
    if (capability.clickBehavior === "select") {
      return decision(IDLE_STATE, { selection: Object.freeze({ key: state.node.key }) });
    }
    return state.node.canNavigate
      ? decision(Object.freeze({ phase: "Navigating", key: state.node.key }), {
          activation: Object.freeze({ key: state.node.key }),
        })
      : decision(IDLE_STATE);
  }
  if (event.type === "ClickRequested") {
    if (capability.clickBehavior === "select") {
      return decision(IDLE_STATE, { selection: Object.freeze({ key: event.node.key }) });
    }
    return event.node.canNavigate
      ? decision(Object.freeze({ phase: "Navigating", key: event.node.key }), {
          activation: Object.freeze({ key: event.node.key }),
        })
      : decision(IDLE_STATE);
  }
  if (event.type === "ActivateRequested") {
    return event.node.canNavigate
      ? decision(Object.freeze({ phase: "Navigating", key: event.node.key }), {
          activation: Object.freeze({ key: event.node.key }),
        })
      : decision(IDLE_STATE);
  }
  if (event.type === "ContextRequested") {
    if (!capability.contextMenu || !event.node.canOpenContext) return decision(state);
    return decision(
      Object.freeze({ phase: "ContextOpen", key: event.node.key }),
      {
        contextMenu: Object.freeze({
          type: "Open",
          key: event.node.key,
          point: point(event.point),
        }),
      },
    );
  }
  return decision(IDLE_STATE, {
    emphasis: Object.freeze({ type: "Clear" }),
    contextMenu: Object.freeze({ type: "Close" }),
  });
}

function decision(
  state: NodeViewerInteractionState,
  commands: Omit<NodeViewerInteractionDecision, "state"> = {},
): NodeViewerInteractionDecision {
  return Object.freeze({ state, ...commands });
}

function point(value: NodeViewerPoint): NodeViewerPoint {
  return Object.freeze({ x: value.x, y: value.y });
}

function distance(left: NodeViewerPoint, right: NodeViewerPoint): number {
  return Math.hypot(right.x - left.x, right.y - left.y);
}

function validThreshold(value: number): boolean {
  return Number.isFinite(value) && value > 0;
}
