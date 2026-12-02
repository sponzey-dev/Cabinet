import type { DesktopAssetSurfaceSnapshot, DesktopOriginalDeletionView } from "./desktop_asset_controller.ts";
import { OriginalAssetDeletionTransportError, type DesktopAssetOriginalDeletionClient } from "./tauri_asset_original_deletion_transport.ts";

export function isOriginalDeletionContextCurrent(snapshot: DesktopAssetSurfaceSnapshot): boolean {
  return Boolean(snapshot.originalDeletion && matches(snapshot, snapshot.originalDeletion));
}

export function requestOriginalDeletionPreview(snapshot: DesktopAssetSurfaceSnapshot): DesktopAssetSurfaceSnapshot {
  const view = snapshot.originalDeletion;
  if (!snapshot.selectedAssetId || busy(snapshot) || (view?.phase === "RecoveryRequired" && matches(snapshot, view))) return snapshot;
  const generation = (snapshot.deletionGeneration ?? 0) + 1;
  return Object.freeze({ ...snapshot, deletionGeneration: generation, originalDeletion: Object.freeze({
    phase: "Previewing" as const, generation, context: Object.freeze({ workspaceId: snapshot.workspaceId,
      assetId: snapshot.selectedAssetId, documentId: snapshot.documentId, scope: snapshot.scope, generation: snapshot.generation }),
  }) });
}
export async function loadOriginalDeletionPreview(client: DesktopAssetOriginalDeletionClient, snapshot: DesktopAssetSurfaceSnapshot): Promise<DesktopAssetSurfaceSnapshot> {
  const view = snapshot.originalDeletion;
  if (!view || view.phase !== "Previewing" || !matches(snapshot, view)) return snapshot;
  try {
    const preview = await client.preview({ workspaceId: view.context.workspaceId, assetId: view.context.assetId });
    return Object.freeze({ ...snapshot, originalDeletion: Object.freeze({ ...view,
      phase: preview.canDelete ? "PreviewReady" : "BlockedReferenced", preview: Object.freeze({ ...preview }) }) });
  } catch (error) { return failed(snapshot, view, error, false); }
}
export function confirmOriginalDeletion(snapshot: DesktopAssetSurfaceSnapshot, operationId: () => string): DesktopAssetSurfaceSnapshot {
  const view = snapshot.originalDeletion;
  if (!view || !matches(snapshot, view) || busy(snapshot) || !view.preview?.canDelete
    || !(view.phase === "PreviewReady" || (view.retryable && view.command && ["Failed", "Busy", "RecoveryRequired"].includes(view.phase)))) return snapshot;
  try {
    const command = view.command ?? Object.freeze({ workspaceId: view.context.workspaceId, assetId: view.context.assetId,
      expectedAssetVersion: view.preview.expectedAssetVersion, operationId: operationId().trim() });
    if (!command.operationId) throw new Error("invalid operation identity");
    return Object.freeze({ ...snapshot, originalDeletion: Object.freeze({ ...view, phase: "Applying", command,
      errorCode: undefined, retryable: undefined }) });
  } catch { return Object.freeze({ ...snapshot, originalDeletion: Object.freeze({ ...view, phase: "Failed",
    errorCode: "asset_original_delete.invalid_input", retryable: false }) }); }
}
export async function executeOriginalDeletion(client: DesktopAssetOriginalDeletionClient, snapshot: DesktopAssetSurfaceSnapshot): Promise<DesktopAssetSurfaceSnapshot> {
  const view = snapshot.originalDeletion;
  if (!view || view.phase !== "Applying" || !view.command || !matches(snapshot, view)) return snapshot;
  try {
    await client.deleteOriginal(view.command);
    return Object.freeze({ ...snapshot, originalDeletion: Object.freeze({ ...view, phase: "Completed", errorCode: undefined, retryable: false }) });
  } catch (error) { return failed(snapshot, view, error, true); }
}
export function mergeOriginalDeletionResult(current: DesktopAssetSurfaceSnapshot, result: DesktopAssetSurfaceSnapshot): DesktopAssetSurfaceSnapshot {
  const view = result.originalDeletion;
  if (!view || current.originalDeletion?.generation !== view.generation || !matches(current, view)) return current;
  if (view.phase !== "Completed") return Object.freeze({ ...current, originalDeletion: view });
  return Object.freeze({ ...current, originalDeletion: view, selectedAssetId: undefined, detailState: "Idle", detail: undefined,
    previewState: "Idle", preview: undefined, openState: "Idle", openErrorCode: undefined,
    previewGeneration: (current.previewGeneration ?? 0) + 1,
    inlineImagePreviewCache: Object.freeze((current.inlineImagePreviewCache ?? []).filter(p => p.assetId !== view.context.assetId)) });
}
export function cancelOriginalDeletion(snapshot: DesktopAssetSurfaceSnapshot): DesktopAssetSurfaceSnapshot {
  if (["Applying", "RecoveryRequired"].includes(snapshot.originalDeletion?.phase ?? "")) return snapshot;
  return Object.freeze({ ...snapshot, originalDeletion: undefined, deletionGeneration: (snapshot.deletionGeneration ?? 0) + 1 });
}
function matches(snapshot: DesktopAssetSurfaceSnapshot, view: DesktopOriginalDeletionView): boolean {
  return snapshot.selectedAssetId === view.context.assetId && snapshot.workspaceId === view.context.workspaceId
    && snapshot.documentId === view.context.documentId && snapshot.scope === view.context.scope
    && snapshot.generation === view.context.generation && snapshot.deletionGeneration === view.generation;
}
function busy(snapshot: DesktopAssetSurfaceSnapshot): boolean {
  return snapshot.state === "Loading" || ["Selecting", "Importing"].includes(snapshot.importState)
    || ["Linking", "Unlinking"].includes(snapshot.mutationState ?? "")
    || (snapshot.originalDeletion?.phase === "Applying" && matches(snapshot, snapshot.originalDeletion));
}
function failed(snapshot: DesktopAssetSurfaceSnapshot, view: DesktopOriginalDeletionView, error: unknown, command: boolean): DesktopAssetSurfaceSnapshot {
  const known = error instanceof OriginalAssetDeletionTransportError;
  return Object.freeze({ ...snapshot, originalDeletion: Object.freeze({ ...view,
    phase: known ? error.status : command ? "RecoveryRequired" : "Failed",
    errorCode: known ? error.code : "COMMAND_BRIDGE_FAILED", retryable: known ? error.retryable : true }) });
}
