import type { TauriInvoke } from "./tauri_home_transport.ts";

export interface OriginalAssetIdentity { readonly workspaceId: string; readonly assetId: string }
export interface OriginalAssetDeletionRequest extends OriginalAssetIdentity {
  readonly expectedAssetVersion: number;
  readonly operationId: string;
}
export interface OriginalAssetDeletionPreview {
  readonly fileName: string;
  readonly expectedAssetVersion: number;
  readonly canDelete: boolean;
  readonly documentReferences: number;
  readonly canvasReferences: number;
}
export interface OriginalAssetDeletionResult { readonly replayed: boolean }
export type OriginalAssetDeletionFailureState = "BlockedReferenced" | "Conflict" | "RecoveryRequired" | "Busy" | "NotFound" | "Failed";
export class OriginalAssetDeletionTransportError extends Error {
  readonly code: string;
  readonly status: OriginalAssetDeletionFailureState;
  readonly retryable: boolean;
  constructor(code: string, status: OriginalAssetDeletionFailureState, retryable: boolean) {
    super(code);
    this.name = "OriginalAssetDeletionTransportError";
    this.code = code;
    this.status = status;
    this.retryable = retryable;
  }
}
export interface DesktopAssetOriginalDeletionClient {
  preview(request: OriginalAssetIdentity): Promise<OriginalAssetDeletionPreview>;
  deleteOriginal(request: OriginalAssetDeletionRequest): Promise<OriginalAssetDeletionResult>;
}
export function createTauriAssetOriginalDeletionTransport(invoke: TauriInvoke): DesktopAssetOriginalDeletionClient {
  return {
    async preview(request) {
      if (!validIdentity(request)) throw new OriginalAssetDeletionTransportError("asset_deletion_preview.invalid_input", "Failed", false);
      const value = await call(invoke, "preview_desktop_asset_original_deletion", {
        workspaceId: request.workspaceId, assetId: request.assetId,
      }, false);
      if (!exactRecord(value, ["ok", "status", "data", "errorCode", "retryable"])) throw bridgeError(false);
      if (value.ok === false) throw failure(value, false);
      const data = value.data;
      if (value.ok !== true || typeof value.status !== "string" || !["PreviewReady", "BlockedReferenced"].includes(value.status)
        || value.errorCode !== null || value.retryable !== false
        || !exactRecord(data, ["fileName", "expectedAssetVersion", "canDelete", "documentReferences", "canvasReferences"])
        || typeof data.fileName !== "string" || !data.fileName.trim() || /[\\/\u0000-\u001f]/.test(data.fileName)
        || !validVersion(data.expectedAssetVersion) || typeof data.canDelete !== "boolean"
        || data.canDelete !== (value.status === "PreviewReady")
        || !validCount(data.documentReferences) || !validCount(data.canvasReferences)) throw bridgeError(false);
      // Eligibility is received from the backend, never inferred from reference counts.
      return Object.freeze({ fileName: data.fileName, expectedAssetVersion: data.expectedAssetVersion,
        canDelete: data.canDelete, documentReferences: data.documentReferences, canvasReferences: data.canvasReferences });
    },
    async deleteOriginal(request) {
      if (!validIdentity(request) || !validVersion(request.expectedAssetVersion)
        || typeof request.operationId !== "string" || !request.operationId.trim()) {
        throw new OriginalAssetDeletionTransportError("asset_original_delete.invalid_input", "Failed", false);
      }
      const value = await call(invoke, "delete_desktop_asset_original", { workspaceId: request.workspaceId,
        assetId: request.assetId, expectedAssetVersion: request.expectedAssetVersion, operationId: request.operationId }, true);
      if (!exactRecord(value, ["ok", "status", "replayed", "errorCode", "retryable"])) throw bridgeError(true);
      if (value.ok === false) throw failure(value, true);
      if (value.ok !== true || value.status !== "Completed" || typeof value.replayed !== "boolean"
        || value.errorCode !== null || value.retryable !== false) throw bridgeError(true);
      return Object.freeze({ replayed: value.replayed });
    },
  };
}

function bridgeError(command: boolean): OriginalAssetDeletionTransportError {
  return new OriginalAssetDeletionTransportError("COMMAND_BRIDGE_FAILED", command ? "RecoveryRequired" : "Failed", true);
}
async function call(invoke: TauriInvoke, name: string, request: Record<string, unknown>, command: boolean): Promise<unknown> {
  try { return await invoke(name, { request }); } catch { throw bridgeError(command); }
}
function exactRecord(value: unknown, keys: readonly string[]): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
    && Object.keys(value).length === keys.length && keys.every((key) => Object.hasOwn(value, key));
}
function validIdentity(value: unknown): value is OriginalAssetIdentity {
  return typeof value === "object" && value !== null && "workspaceId" in value && "assetId" in value
    && typeof value.workspaceId === "string" && value.workspaceId.trim().length > 0
    && typeof value.assetId === "string" && /^[a-f0-9]{64}$/i.test(value.assetId);
}
function validVersion(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value > 0 && value <= 0xffff_ffff;
}
function validCount(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}
function failure(value: Record<string, unknown>, command: boolean): OriginalAssetDeletionTransportError {
  const states = ["BlockedReferenced", "Conflict", "RecoveryRequired", "Busy", "NotFound", "Failed"];
  const code = value.errorCode;
  if (typeof value.status !== "string" || !states.includes(value.status) || typeof value.retryable !== "boolean"
    || (command ? value.replayed !== false : value.data !== null)
    || typeof code !== "string" || !(code === "COMMAND_BRIDGE_FAILED" || code === "SEARCH_INDEX_UNAVAILABLE"
      || /^(asset_original_delete|asset_deletion_preview|workspace_mutation_claim|asset_metadata|current_asset_reference_reader|asset_store|asset_search_index|asset_original_deletion_repository|asset_original_deletion_operation)\.[a-z_]{1,64}$/.test(code))) {
    return bridgeError(command);
  }
  return new OriginalAssetDeletionTransportError(code, value.status as OriginalAssetDeletionFailureState, value.retryable);
}
