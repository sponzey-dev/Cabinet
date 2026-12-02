import type { LocalDesktopCommandClient } from "@sponzey-cabinet/client-core";
import type { DesktopAssetImportPickerClient } from "./tauri_asset_import_transport.ts";
import type { DesktopProjectionTransport } from "./tauri_projection_transport.ts";
import { synchronizeCurrentDocumentProjections } from "./desktop_projection_synchronizer.ts";

export async function preparePackagedUnusedAssetFixture(
  assets: Pick<DesktopAssetImportPickerClient, "importInlineImage" | "getImportStatus" | "unlink">,
  documents: Pick<LocalDesktopCommandClient, "getCurrentDocument">,
  documentId: string,
  preservedAssetId: string,
  operationId: string,
  delay: (milliseconds: number) => Promise<void>,
  projection: Pick<DesktopProjectionTransport, "requestReindex" | "runWorker" | "getFreshness">,
  reportProjectionResult: (stage: string) => Promise<void> = async () => {},
): Promise<string> {
  if (!documentId.trim() || !operationId.trim() || !/^[a-f0-9]{64}$/i.test(preservedAssetId)) {
    throw new Error("PACKAGED_UI_UNUSED_FIXTURE_INVALID");
  }
  const query = { queryName: "get-current-document" as const, workspaceId: "workspace-1", documentId };
  const before = await documents.getCurrentDocument(query);
  let result = await assets.importInlineImage({ workspaceId: "workspace-1", documentId,
    fileName: "unused-smoke-pixel.png", mediaType: "image/png", label: "Unused smoke pixel",
    dataBase64: "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aWQAAAABJRU5ErkJggg==",
    attachmentOperationId: operationId, expectedCurrentVersionToken: before.versionId });
  const complete = () => result.state === "completed" && !result.errorCode && !result.repairRequired;
  for (let poll = 0; !complete() && poll < 200; poll++) {
    const transient = result.errorCode === "asset_graph_reindex.repository_conflict" && result.retryable && result.repairRequired;
    if (result.operationId !== operationId || (result.errorCode && !transient)
      || result.state.endsWith("_failed") || ["failed", "conflict", "cancelled"].includes(result.state)) {
      throw new Error("PACKAGED_UI_UNUSED_FIXTURE_IMPORT_FAILED");
    }
    await delay(25);
    result = await assets.getImportStatus({ workspaceId: "workspace-1", operationId });
  }
  if (!complete() || result.operationId !== operationId || !result.assetId
    || !/^[a-f0-9]{64}$/i.test(result.assetId) || result.assetId === preservedAssetId) {
    throw new Error("PACKAGED_UI_UNUSED_FIXTURE_IMPORT_UNVERIFIED");
  }
  const attached = await documents.getCurrentDocument(query);
  if (attached.body !== before.body || attached.title !== before.title) {
    throw new Error("PACKAGED_UI_UNUSED_FIXTURE_DOCUMENT_CHANGED");
  }
  await synchronizeFixtureVersion(attached.versionId);
  const unlinked = await assets.unlink({ workspaceId: "workspace-1", documentId, assetId: result.assetId,
    operationId: `${operationId}-unlink`, expectedCurrentVersionToken: attached.versionId });
  if (unlinked.delta !== "unlinked" || !["fresh", "replayed"].includes(unlinked.outcome)
    || !Number.isSafeInteger(unlinked.revisionNumber) || unlinked.revisionNumber < 1) {
    throw new Error("PACKAGED_UI_UNUSED_FIXTURE_UNLINK_UNVERIFIED");
  }
  const after = await documents.getCurrentDocument(query);
  if (after.body !== before.body || after.title !== before.title) {
    throw new Error("PACKAGED_UI_UNUSED_FIXTURE_DOCUMENT_CHANGED");
  }
  await synchronizeFixtureVersion(after.versionId);
  return result.assetId;

  async function synchronizeFixtureVersion(expectedVersion: string): Promise<void> {
    const synchronized = await synchronizeCurrentDocumentProjections(projection, "workspace-1", documentId);
    if (synchronized.state !== "Completed") {
      await reportProjectionResult(`unused-${synchronized.errorCode.toLowerCase().replaceAll("_", "-")}`);
      throw new Error("PACKAGED_UI_UNUSED_FIXTURE_PROJECTION_UNVERIFIED");
    }
    if (synchronized.sourceRevision !== expectedVersion) {
      await reportProjectionResult("unused-projection-version-mismatch");
      throw new Error("PACKAGED_UI_UNUSED_FIXTURE_PROJECTION_UNVERIFIED");
    }
  }
}
