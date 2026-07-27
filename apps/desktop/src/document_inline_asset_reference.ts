export interface InlineAssetReferenceAsset {
  readonly assetId: string;
  readonly label?: string;
  readonly fileName?: string;
  readonly mediaType: string;
}

export interface InlineAssetReferenceImportOperation {
  readonly stage: string;
  readonly assetId?: string;
  readonly displayName?: string;
}

export function appendCompletedImageAssetReferences(
  body: string,
  assets: readonly InlineAssetReferenceAsset[],
  operations: readonly InlineAssetReferenceImportOperation[],
): string {
  const assetsById = new Map(assets.map((asset) => [asset.assetId, asset]));
  const references: string[] = [];
  const seen = new Set<string>();

  for (const operation of operations) {
    const assetId = operation.assetId;
    if (!assetId || operation.stage !== "Completed" || seen.has(assetId)) continue;
    seen.add(assetId);
    if (body.includes(`![[asset:${assetId}|`)) continue;

    const asset = assetsById.get(assetId);
    if (!asset || !asset.mediaType.startsWith("image/")) continue;
    const label = sanitizeAssetReferenceLabel(asset.label || asset.fileName || operation.displayName || "첨부 이미지");
    references.push(`![[asset:${assetId}|${label}]]`);
  }

  if (references.length === 0) return body;
  const baseBody = hasUnattachedImageFallback(body) ? removeUnattachedImageFallbacks(body) : body;
  const separator = baseBody.trim().length === 0 ? "" : "\n\n";
  return `${baseBody.trimEnd()}${separator}${references.join("\n\n")}`;
}

export function repairUnattachedImageFallbackReferences(
  body: string,
  assets: readonly InlineAssetReferenceAsset[],
): string {
  if (!hasUnattachedImageFallback(body)) return body;
  const references = createMissingImageAssetReferences(body, assets);
  if (references.length === 0) return body;
  const cleanedBody = removeUnattachedImageFallbacks(body);
  const separator = cleanedBody.trim().length === 0 ? "" : "\n\n";
  return `${cleanedBody.trimEnd()}${separator}${references.join("\n\n")}`;
}

function createMissingImageAssetReferences(
  body: string,
  assets: readonly InlineAssetReferenceAsset[],
): readonly string[] {
  return assets
    .filter((asset) => asset.mediaType.startsWith("image/"))
    .filter((asset) => !body.includes(`![[asset:${asset.assetId}|`))
    .map((asset) => {
      const label = sanitizeAssetReferenceLabel(asset.label || asset.fileName || "첨부 이미지");
      return `![[asset:${asset.assetId}|${label}]]`;
    });
}

function hasUnattachedImageFallback(body: string): boolean {
  return (
    unattachedImageFallbackPattern().test(body) ||
    emptyEditorImagePlaceholderPattern().test(body) ||
    uploadTextPlaceholderPattern().test(body)
  );
}

function removeUnattachedImageFallbacks(body: string): string {
  return body
    .replace(unattachedImageFallbackPattern(), "")
    .replace(emptyEditorImagePlaceholderPattern(), "")
    .replace(uploadTextPlaceholderPattern(), "")
    .replace(/\n{3,}/gu, "\n\n")
    .trimEnd();
}

function unattachedImageFallbackPattern(): RegExp {
  return /^>\s+.+? 파일은 아직 문서 첨부로 저장되지 않았습니다\. 오른쪽 첨부 파일에서 다시 추가하세요\.\s*$/gmu;
}

function emptyEditorImagePlaceholderPattern(): RegExp {
  return /^!\[[^\]\n]*\]\(\s*(?:"[^"\n]*")?\s*\)\s*$/gmu;
}

function uploadTextPlaceholderPattern(): RegExp {
  return /^\s*(?:Upload file(?:\s+or paste link)?|or paste link)\s*$/gmu;
}

function sanitizeAssetReferenceLabel(value: string): string {
  const sanitized = value.replace(/[\u0000-\u001f\u007f\]]/gu, "").trim();
  return sanitized || "첨부 이미지";
}
