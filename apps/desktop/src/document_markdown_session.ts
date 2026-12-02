import { restoreCabinetMarkdownSyntax } from "./milkdown_cabinet_syntax_contract.ts";

export type DocumentMarkdownSessionState =
  | "Clean"
  | "DirtyFromMilkdown"
  | "DirtyFromSource"
  | "SourceOpenWithRevision"
  | "SourceConflict"
  | "Saving"
  | "SaveFailed";

export type DocumentMarkdownSyncCommand =
  | { readonly kind: "ApplyToMilkdown"; readonly body: string; readonly revision: number }
  | { readonly kind: "ApplyToSource"; readonly body: string; readonly revision: number }
  | { readonly kind: "BlockSave"; readonly errorCode: DocumentMarkdownSessionErrorCode }
  | { readonly kind: "Noop" };

export type DocumentMarkdownSessionErrorCode =
  | "DOCUMENT_SOURCE_REVISION_CONFLICT"
  | "DOCUMENT_MARKDOWN_SAVE_FAILED";

export interface DocumentMarkdownSession {
  readonly state: DocumentMarkdownSessionState;
  readonly body: string;
  readonly revision: number;
  readonly sourceOpenRevision?: number;
}

export interface CreateDocumentMarkdownSessionInput {
  readonly body: string;
  readonly revision: number;
}

export interface DocumentMarkdownSessionTransitionResult {
  readonly session: DocumentMarkdownSession;
  readonly command: DocumentMarkdownSyncCommand;
  readonly errorCode?: DocumentMarkdownSessionErrorCode;
}

export function createDocumentMarkdownSession(
  input: CreateDocumentMarkdownSessionInput,
): DocumentMarkdownSession {
  return {
    state: "Clean",
    body: normalizeCabinetMarkdownSource(input.body),
    revision: input.revision,
  };
}

export function normalizeCabinetMarkdownSource(markdown: string): string {
  return restoreCabinetMarkdownSyntax(markdown);
}

export function openSourceSurface(
  session: DocumentMarkdownSession,
): DocumentMarkdownSessionTransitionResult {
  if (session.state === "SourceConflict") {
    return blockSourceConflict(session);
  }

  const next = {
    ...session,
    state: "SourceOpenWithRevision" as const,
    sourceOpenRevision: session.revision,
  };

  return {
    session: next,
    command: { kind: "ApplyToSource", body: next.body, revision: next.revision },
  };
}

export function applyMilkdownMarkdownChange(
  session: DocumentMarkdownSession,
  body: string,
): DocumentMarkdownSessionTransitionResult {
  const normalizedBody = normalizeCabinetMarkdownSource(body);
  if (normalizedBody === session.body) {
    return { session, command: { kind: "Noop" } };
  }

  if (session.state === "SourceOpenWithRevision") {
    return blockSourceConflict({
      ...session,
      state: "SourceConflict",
      body: normalizedBody,
      revision: session.revision + 1,
    });
  }

  const next = {
    state: "DirtyFromMilkdown" as const,
    body: normalizedBody,
    revision: session.revision + 1,
  };

  return {
    session: next,
    command: { kind: "Noop" },
  };
}

export function applySourceMarkdownChange(
  session: DocumentMarkdownSession,
  body: string,
): DocumentMarkdownSessionTransitionResult {
  if (session.state === "SourceConflict") {
    return blockSourceConflict(session);
  }

  if (body === session.body) {
    return { session, command: { kind: "Noop" } };
  }

  const next = {
    state: "DirtyFromSource" as const,
    body,
    revision: session.revision + 1,
  };

  return {
    session: next,
    command: { kind: "ApplyToMilkdown", body: next.body, revision: next.revision },
  };
}

export function requestDocumentMarkdownSessionSave(
  session: DocumentMarkdownSession,
): DocumentMarkdownSessionTransitionResult {
  if (session.state === "SourceConflict") {
    return blockSourceConflict(session);
  }

  if (session.state === "Clean" || session.state === "SourceOpenWithRevision") {
    return { session, command: { kind: "Noop" } };
  }

  return {
    session: { ...session, state: "Saving" },
    command: { kind: "Noop" },
  };
}

function blockSourceConflict(
  session: DocumentMarkdownSession,
): DocumentMarkdownSessionTransitionResult {
  return {
    session,
    command: { kind: "BlockSave", errorCode: "DOCUMENT_SOURCE_REVISION_CONFLICT" },
    errorCode: "DOCUMENT_SOURCE_REVISION_CONFLICT",
  };
}
