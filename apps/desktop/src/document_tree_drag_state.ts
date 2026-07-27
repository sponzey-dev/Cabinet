export type DocumentTreeDragState =
  | { readonly status: "Idle" }
  | { readonly status: "Dragging"; readonly documentKey: string };

export type DocumentTreeDragEvent =
  | { readonly type: "Start"; readonly documentKey: string }
  | { readonly type: "DropOnGroup"; readonly groupId: string }
  | { readonly type: "DropOnRoot" }
  | { readonly type: "Cancel" };

export interface DocumentTreeDragTransition {
  readonly state: DocumentTreeDragState;
  readonly move?: {
    readonly documentKey: string;
    readonly groupId: string | undefined;
  };
}

const IDLE_STATE: DocumentTreeDragState = Object.freeze({ status: "Idle" });

export function createIdleDocumentTreeDragState(): DocumentTreeDragState {
  return IDLE_STATE;
}

export function transitionDocumentTreeDrag(
  state: DocumentTreeDragState,
  event: DocumentTreeDragEvent,
): DocumentTreeDragTransition {
  if (event.type === "Start") {
    const documentKey = event.documentKey.trim();
    return documentKey
      ? { state: Object.freeze({ status: "Dragging", documentKey }) }
      : { state: IDLE_STATE };
  }
  if (event.type === "Cancel" || state.status !== "Dragging") {
    return { state: IDLE_STATE };
  }
  if (event.type === "DropOnGroup") {
    return {
      state: IDLE_STATE,
      move: Object.freeze({ documentKey: state.documentKey, groupId: event.groupId }),
    };
  }
  return {
    state: IDLE_STATE,
    move: Object.freeze({ documentKey: state.documentKey, groupId: undefined }),
  };
}
