export interface EditorBlobImageReference {
  readonly sourceText: string;
  readonly alt: string;
  readonly blobUrl: string;
  readonly range: {
    readonly start: number;
    readonly end: number;
  };
}

export interface EditorBlobImageReplacement {
  readonly sourceText: string;
  readonly assetId: string;
  readonly label: string;
}

export interface BrowserBlobImagePayload {
  readonly reference: EditorBlobImageReference;
  readonly fileName: string;
  readonly mediaType: string;
  readonly dataBase64: string;
  readonly byteSize: number;
}

const blobImagePattern = /!\[([^\]\n]*)\]\((blob:[^) \n]+)\)/gu;
const supportedImageMediaTypes = new Set([
  "image/png",
  "image/jpeg",
  "image/gif",
  "image/webp",
  "image/svg+xml",
]);

export function findEditorBlobImageReferences(markdown: string): readonly EditorBlobImageReference[] {
  const references: EditorBlobImageReference[] = [];
  let match: RegExpExecArray | null;
  blobImagePattern.lastIndex = 0;
  while ((match = blobImagePattern.exec(markdown)) !== null) {
    references.push(Object.freeze({
      sourceText: match[0],
      alt: unescapeMarkdownImageAlt(match[1] ?? ""),
      blobUrl: match[2] ?? "",
      range: Object.freeze({ start: match.index, end: match.index + match[0].length }),
    }));
  }
  return Object.freeze(references);
}

export function hasEditorBlobImageReference(markdown: string): boolean {
  blobImagePattern.lastIndex = 0;
  return blobImagePattern.test(markdown);
}

export function replaceEditorBlobImageReferences(
  markdown: string,
  replacements: readonly EditorBlobImageReplacement[],
): string {
  if (replacements.length === 0) return markdown;
  const replacementsBySource = new Map(replacements.map((replacement) => [replacement.sourceText, replacement]));
  return markdown.replace(blobImagePattern, (sourceText: string) => {
    const replacement = replacementsBySource.get(sourceText);
    if (!replacement) return sourceText;
    return `![[asset:${replacement.assetId}|${sanitizeInlineImageLabel(replacement.label)}]]`;
  });
}

export async function readBrowserBlobImagePayload(
  reference: EditorBlobImageReference,
  fetchBlob: (url: string) => Promise<Blob>,
): Promise<BrowserBlobImagePayload> {
  const blob = await fetchBlob(reference.blobUrl);
  const mediaType = normalizeImageMediaType(blob.type);
  if (!supportedImageMediaTypes.has(mediaType) || blob.size <= 0) {
    throw new Error("INLINE_IMAGE_UNSUPPORTED_SOURCE");
  }
  return Object.freeze({
    reference,
    fileName: createInlineImageFileName(reference.alt, mediaType),
    mediaType,
    dataBase64: await blobToBase64(blob),
    byteSize: blob.size,
  });
}

export function sanitizeInlineImageLabel(value: string): string {
  const sanitized = value.replace(/[\u0000-\u001f\u007f\]]/gu, "").trim();
  return sanitized || "첨부 이미지";
}

function createInlineImageFileName(alt: string, mediaType: string): string {
  const label = sanitizeInlineImageLabel(alt)
    .replace(/[\\/:*?"<>|]/gu, " ")
    .replace(/\s+/gu, " ")
    .trim()
    .slice(0, 80) || "첨부 이미지";
  return `${label}.${extensionForMediaType(mediaType)}`;
}

function extensionForMediaType(mediaType: string): string {
  switch (mediaType) {
    case "image/jpeg":
      return "jpg";
    case "image/gif":
      return "gif";
    case "image/webp":
      return "webp";
    case "image/svg+xml":
      return "svg";
    default:
      return "png";
  }
}

function normalizeImageMediaType(value: string): string {
  return value.trim().toLowerCase() || "application/octet-stream";
}

function unescapeMarkdownImageAlt(value: string): string {
  return value.replace(/\\\]/gu, "]").replace(/\\\\/gu, "\\");
}

async function blobToBase64(blob: Blob): Promise<string> {
  const buffer = await blob.arrayBuffer();
  if (typeof Buffer !== "undefined") {
    return Buffer.from(buffer).toString("base64");
  }
  let binary = "";
  for (const byte of new Uint8Array(buffer)) binary += String.fromCharCode(byte);
  return btoa(binary);
}
