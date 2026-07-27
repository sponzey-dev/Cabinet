import type { EditorSourceRange } from "@sponzey-cabinet/editor";

import type {
  MilkdownCabinetSyntaxFallback,
  MilkdownCabinetSyntaxToken,
} from "./milkdown_cabinet_syntax_contract.ts";

export type MilkdownCabinetSyntaxAction =
  | "OpenLinkedDocument"
  | "OpenAssetPreview"
  | "OpenSourceEditor";

export type MilkdownCabinetSyntaxActionErrorCode =
  | "CABINET_SYNTAX_ACTION_TOKEN_MISMATCH"
  | "CABINET_SYNTAX_ACTION_MISSING_SOURCE_RANGE";

export interface MilkdownCabinetSyntaxActionBridgeCallbacks {
  readonly onOpenDocument: (target: string, label?: string) => void;
  readonly onOpenAssetPreview: (assetId: string, label: string) => void;
  readonly onOpenSourceEditor: (range: EditorSourceRange) => void;
}

export interface MilkdownCabinetSyntaxActionRequest {
  readonly action: MilkdownCabinetSyntaxAction;
  readonly token?: MilkdownCabinetSyntaxToken;
  readonly fallback?: MilkdownCabinetSyntaxFallback;
}

export type MilkdownCabinetSyntaxActionResult =
  | { readonly status: "Handled" }
  | { readonly status: "FallbackRequired"; readonly range: EditorSourceRange }
  | { readonly status: "Rejected"; readonly errorCode: MilkdownCabinetSyntaxActionErrorCode };

export interface MilkdownCabinetSyntaxActionBridge {
  readonly handleAction: (request: MilkdownCabinetSyntaxActionRequest) => MilkdownCabinetSyntaxActionResult;
}

export function createMilkdownCabinetSyntaxActionBridge(
  callbacks: MilkdownCabinetSyntaxActionBridgeCallbacks,
): MilkdownCabinetSyntaxActionBridge {
  return {
    handleAction(request) {
      if (request.action === "OpenLinkedDocument") {
        return handleOpenLinkedDocument(callbacks, request.token);
      }
      if (request.action === "OpenAssetPreview") {
        return handleOpenAssetPreview(callbacks, request.token);
      }
      return handleOpenSourceEditor(callbacks, request);
    },
  };
}

function handleOpenLinkedDocument(
  callbacks: MilkdownCabinetSyntaxActionBridgeCallbacks,
  token: MilkdownCabinetSyntaxToken | undefined,
): MilkdownCabinetSyntaxActionResult {
  if (!token || token.kind !== "wikilink" || !token.target) {
    return { status: "Rejected", errorCode: "CABINET_SYNTAX_ACTION_TOKEN_MISMATCH" };
  }
  callbacks.onOpenDocument(token.target, token.label ?? token.displayLabel);
  return { status: "Handled" };
}

function handleOpenAssetPreview(
  callbacks: MilkdownCabinetSyntaxActionBridgeCallbacks,
  token: MilkdownCabinetSyntaxToken | undefined,
): MilkdownCabinetSyntaxActionResult {
  if (!token || token.kind !== "asset_reference" || !token.assetId) {
    return { status: "Rejected", errorCode: "CABINET_SYNTAX_ACTION_TOKEN_MISMATCH" };
  }
  callbacks.onOpenAssetPreview(token.assetId, token.label ?? token.displayLabel);
  return { status: "Handled" };
}

function handleOpenSourceEditor(
  callbacks: MilkdownCabinetSyntaxActionBridgeCallbacks,
  request: MilkdownCabinetSyntaxActionRequest,
): MilkdownCabinetSyntaxActionResult {
  const range = request.fallback?.sourceRange ?? request.token?.sourceRange;
  if (!range) {
    return { status: "Rejected", errorCode: "CABINET_SYNTAX_ACTION_MISSING_SOURCE_RANGE" };
  }
  callbacks.onOpenSourceEditor(range);
  return { status: "Handled" };
}
