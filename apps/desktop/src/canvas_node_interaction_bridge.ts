import {
  createIdleNodeViewerInteractionState,
  transitionNodeViewerInteraction,
  type NodeViewerInteractionDecision,
  type NodeViewerNodeCapability,
} from "./node_viewer_interaction_policy.ts";
import { createTopologyViewerCapability } from "./topology_viewer_contract.ts";

export interface CanvasNodeInteractionInput {
  readonly nodeId: string;
  readonly targetKind: "document" | "attachment" | "external" | "text";
  readonly targetStatus: "available" | "missing";
  readonly draggable?: boolean;
}

export function toCanvasNodeCapability(
  input: CanvasNodeInteractionInput,
): NodeViewerNodeCapability {
  if (!input.nodeId) throw new Error("CANVAS_NODE_ID_INVALID");
  return Object.freeze({
    key: input.nodeId,
    canNavigate: input.targetStatus === "available"
      && (input.targetKind === "document" || input.targetKind === "attachment"),
    canOpenContext: true,
    canDrag: input.draggable !== false,
  });
}

export function decideCanvasNodeInteraction(
  node: NodeViewerNodeCapability,
  intent: "select" | "activate",
): NodeViewerInteractionDecision {
  return transitionNodeViewerInteraction(
    createIdleNodeViewerInteractionState(),
    intent === "select"
      ? { type: "ClickRequested", node }
      : { type: "ActivateRequested", node },
    createTopologyViewerCapability("canvas"),
  );
}

export function decideCanvasNodeEmphasis(
  node: NodeViewerNodeCapability,
  active: boolean,
): NodeViewerInteractionDecision {
  return transitionNodeViewerInteraction(
    active
      ? createIdleNodeViewerInteractionState()
      : Object.freeze({ phase: "Hovered" as const, key: node.key }),
    active
      ? { type: "PointerEntered", node }
      : { type: "PointerLeft", key: node.key },
    createTopologyViewerCapability("canvas"),
  );
}

export function decideCanvasNodeContextInteraction(
  node: NodeViewerNodeCapability,
  point: Readonly<{ readonly x: number; readonly y: number }>,
): NodeViewerInteractionDecision {
  return transitionNodeViewerInteraction(
    createIdleNodeViewerInteractionState(),
    { type: "ContextRequested", node, point },
    createTopologyViewerCapability("canvas"),
  );
}
