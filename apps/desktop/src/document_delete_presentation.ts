export type DocumentDeletePresentationState =
  | Readonly<{ status: "Idle" }>
  | DocumentDeleteIdentity & Readonly<{ status: "Confirming" }>
  | DocumentDeleteIdentity & Readonly<{ status: "Deleting" }>
  | DocumentDeleteIdentity & Readonly<{
      status: "Failed";
      errorCode: string;
      retryable: boolean;
    }>;

export interface DocumentDeleteIdentity {
  readonly workspaceId: string;
  readonly documentId: string;
  readonly expectedVersionId: string;
  readonly title: string;
}

export type DocumentDeletePresentationEvent =
  | ({ readonly type: "Request" } & DocumentDeleteIdentity)
  | Readonly<{ type: "Cancel" }>
  | Readonly<{ type: "Confirm" }>
  | Readonly<{ type: "Succeeded"; documentId: string; deletedVersionId: string }>
  | Readonly<{ type: "Failed"; documentId: string; errorCode: string; retryable: boolean }>;

export interface DocumentDeletePresentationTransition {
  readonly state: DocumentDeletePresentationState;
  readonly errorCode?:
    | "DOCUMENT_DELETE_INVALID_TRANSITION"
    | "DOCUMENT_DELETE_IDENTITY_MISMATCH";
}

export function createDocumentDeletePresentationState(): DocumentDeletePresentationState {
  return Object.freeze({ status: "Idle" });
}

export function transitionDocumentDeletePresentation(
  state: DocumentDeletePresentationState,
  event: DocumentDeletePresentationEvent,
): DocumentDeletePresentationTransition {
  if (state.status === "Idle" && event.type === "Request" && validIdentity(event)) {
    return { state: Object.freeze({ status: "Confirming", ...identityOf(event) }) };
  }
  if ((state.status === "Confirming" || state.status === "Failed") && event.type === "Cancel") {
    return { state: createDocumentDeletePresentationState() };
  }
  if ((state.status === "Confirming" || state.status === "Failed") && event.type === "Confirm") {
    return { state: Object.freeze({ status: "Deleting", ...identityOf(state) }) };
  }
  if (state.status === "Deleting" && event.type === "Succeeded") {
    if (event.documentId !== state.documentId || event.deletedVersionId !== state.expectedVersionId) {
      return { state, errorCode: "DOCUMENT_DELETE_IDENTITY_MISMATCH" };
    }
    return { state: createDocumentDeletePresentationState() };
  }
  if (state.status === "Deleting" && event.type === "Failed") {
    if (event.documentId !== state.documentId) {
      return { state, errorCode: "DOCUMENT_DELETE_IDENTITY_MISMATCH" };
    }
    return {
      state: Object.freeze({
        status: "Failed",
        ...identityOf(state),
        errorCode: event.errorCode,
        retryable: event.retryable,
      }),
    };
  }
  return { state, errorCode: "DOCUMENT_DELETE_INVALID_TRANSITION" };
}

function identityOf(identity: DocumentDeleteIdentity): DocumentDeleteIdentity {
  return {
    workspaceId: identity.workspaceId,
    documentId: identity.documentId,
    expectedVersionId: identity.expectedVersionId,
    title: identity.title,
  };
}

function validIdentity(identity: DocumentDeleteIdentity): boolean {
  return Boolean(
    identity.workspaceId.trim()
    && identity.documentId.trim()
    && identity.expectedVersionId.trim()
    && identity.title.trim(),
  );
}
