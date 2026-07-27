import type {
  DocumentLinkSuggestionProvider,
} from "./document_link_suggestion_controller.ts";

export interface DocumentLinkActivationInput {
  readonly workspaceHandle: string;
  readonly currentDocumentHandle: string;
  readonly target: string;
  readonly requestGeneration: number;
  readonly suggestionProvider: DocumentLinkSuggestionProvider;
  readonly onOpen: (documentHandle: string) => void;
}

export type DocumentLinkActivationResult =
  | { readonly status: "Opened"; readonly documentHandle: string }
  | { readonly status: "Missing" }
  | { readonly status: "Ambiguous" }
  | { readonly status: "InvalidTarget" }
  | { readonly status: "Stale" }
  | { readonly status: "Unavailable" };

const ACTIVATION_CANDIDATE_LIMIT = 8;

export async function activateDocumentLink(
  input: DocumentLinkActivationInput,
): Promise<DocumentLinkActivationResult> {
  const normalizedTarget = normalizeTitle(input.target);
  if (!normalizedTarget) return { status: "InvalidTarget" };

  try {
    const result = await input.suggestionProvider.search({
      workspaceHandle: input.workspaceHandle,
      currentDocumentHandle: input.currentDocumentHandle,
      normalizedQuery: normalizedTarget,
      limit: ACTIVATION_CANDIDATE_LIMIT,
      requestGeneration: input.requestGeneration,
    });
    if (result.requestGeneration !== input.requestGeneration) {
      return { status: "Stale" };
    }

    const exact = result.candidates.filter(
      (candidate) => normalizeTitle(candidate.title) === normalizedTarget,
    );
    if (
      exact.length > 1
      || exact.some((candidate) => candidate.availability === "Ambiguous")
    ) {
      return { status: "Ambiguous" };
    }
    const candidate = exact[0];
    if (!candidate || candidate.availability !== "Selectable") {
      return { status: "Missing" };
    }

    input.onOpen(candidate.documentHandle);
    return {
      status: "Opened",
      documentHandle: candidate.documentHandle,
    };
  } catch {
    return { status: "Unavailable" };
  }
}

function normalizeTitle(value: string): string {
  return value.normalize("NFC").trim().toLocaleLowerCase("und");
}
