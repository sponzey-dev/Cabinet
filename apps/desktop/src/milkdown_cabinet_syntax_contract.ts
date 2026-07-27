import {
  findAssetReferenceDecorations,
  findWikilinkDecorations,
  type EditorSourceRange,
} from "@sponzey-cabinet/editor";

export type MilkdownCabinetReferenceState = "Resolved" | "Missing" | "Failed";
export type MilkdownCabinetTokenKind = "wikilink" | "asset_reference";
export type MilkdownCabinetFallbackReason = "callout" | "raw_html" | "uncertain_source";

export interface MilkdownCabinetReferenceResolution {
  readonly state: MilkdownCabinetReferenceState;
  readonly label: string;
}

export interface MilkdownCabinetSyntaxPresentationInput {
  readonly source: string;
  readonly resolveDocumentLabel: (target: string) => MilkdownCabinetReferenceResolution;
  readonly resolveAssetLabel: (assetId: string) => MilkdownCabinetReferenceResolution;
}

export interface MilkdownCabinetEditorPresentationOptions {
  readonly resolveAssetPreviewDataUrl?: (assetId: string) => string | undefined;
}

export interface MilkdownCabinetAssetImageRegistryEntry {
  readonly assetId: string;
  readonly label: string;
  readonly source: string;
}

export interface MilkdownCabinetEditorPresentationResult {
  readonly markdown: string;
  readonly assetImageRegistry: readonly MilkdownCabinetAssetImageRegistryEntry[];
}

export interface MilkdownCabinetSyntaxToken {
  readonly kind: MilkdownCabinetTokenKind;
  readonly displayState: MilkdownCabinetReferenceState;
  readonly displayLabel: string;
  readonly target?: string;
  readonly assetId?: string;
  readonly label?: string;
  readonly sourceText: string;
  readonly sourceRange: EditorSourceRange;
  readonly userFacingMarkup: string;
}

export interface MilkdownCabinetSyntaxFallback {
  readonly reason: MilkdownCabinetFallbackReason;
  readonly sourceRange: EditorSourceRange;
  readonly action: "OpenSourceEditor";
  readonly userFacingMarkup: string;
}

export interface MilkdownCabinetSyntaxPresentation {
  readonly tokens: readonly MilkdownCabinetSyntaxToken[];
  readonly fallbacks: readonly MilkdownCabinetSyntaxFallback[];
}

export function createMilkdownCabinetSyntaxPresentation(
  input: MilkdownCabinetSyntaxPresentationInput,
): MilkdownCabinetSyntaxPresentation {
  const tokens = [
    ...createWikilinkTokens(input),
    ...createAssetReferenceTokens(input),
  ].sort((left, right) => left.sourceRange.start - right.sourceRange.start);

  return {
    tokens,
    fallbacks: findSourceEditFallbacks(input.source),
  };
}

export function serializeMilkdownCabinetSyntaxToken(
  token: MilkdownCabinetSyntaxToken,
): string {
  return token.sourceText;
}

export function presentCabinetMarkdownForEditor(
  markdown: string,
  options: MilkdownCabinetEditorPresentationOptions = {},
): string {
  return presentCabinetMarkdownForEditorWithRegistry(markdown, options).markdown;
}

export function presentCabinetMarkdownForEditorWithRegistry(
  markdown: string,
  options: MilkdownCabinetEditorPresentationOptions = {},
): MilkdownCabinetEditorPresentationResult {
  const tokens = findAssetReferenceDecorations(markdown)
    .sort((left, right) => right.range.start - left.range.start);
  let presented = markdown;
  const registry: MilkdownCabinetAssetImageRegistryEntry[] = [];
  for (const token of tokens) {
    const preview = options.resolveAssetPreviewDataUrl?.(token.assetId);
    const label = token.label.trim() || "첨부 이미지";
    const source = isSafeImageDataUrl(preview)
      ? preview
      : createAssetPlaceholderDataUrl(label);
    registry.push(Object.freeze({ assetId: token.assetId, label, source }));
    const replacement = `![${escapeMarkdownImageAlt(label)}](${source})`;
    presented = `${presented.slice(0, token.range.start)}${replacement}${presented.slice(token.range.end)}`;
  }
  return Object.freeze({
    markdown: presented,
    assetImageRegistry: Object.freeze(registry),
  });
}

export function restoreCabinetMarkdownSyntax(markdown: string): string {
  return markdown
    .replace(/!\[([^\]\n]*)\]\(([^)\n\s]+)#cabinet-asset:([^\)\s]+)\)/gu, (_match, label: string, _source: string, encodedAssetId: string) => {
      const assetId = decodeURIComponent(encodedAssetId);
      const safeLabel = label.trim() || "첨부 이미지";
      return `![[asset:${assetId}|${safeLabel}]]`;
    })
    .replace(/!\[([^\]\n]*)\]\([^)\n\s]+ "cabinet-asset:([^")]+)"\)/gu, (_match, label: string, encodedAssetId: string) => {
      const assetId = decodeURIComponent(encodedAssetId);
      const safeLabel = label.trim() || "첨부 이미지";
      return `![[asset:${assetId}|${safeLabel}]]`;
    })
    .replace(/!\[([^\]\n]*)\]\(blob:[^)]+?\)/gu, (_match, label: string) => {
      const safeLabel = label.trim() || "이미지";
      return `> ${safeLabel} 파일은 아직 문서 첨부로 저장되지 않았습니다. 오른쪽 첨부 파일에서 다시 추가하세요.`;
    })
    .replace(/^!\[([^\]\n]*)\]\(\s*(?:"[^"\n]*")?\s*\)\s*$/gmu, (_match, label: string) => {
      const safeLabel = label.trim() || "이미지";
      return `> ${safeLabel} 파일은 아직 문서 첨부로 저장되지 않았습니다. 오른쪽 첨부 파일에서 다시 추가하세요.`;
    })
    .replaceAll("\\[\\[", "[[")
    .replaceAll("\\]\\]", "]]");
}

export function restoreCabinetMarkdownSyntaxWithRegistry(
  markdown: string,
  registry: readonly MilkdownCabinetAssetImageRegistryEntry[] = [],
): string {
  if (registry.length === 0) return restoreCabinetMarkdownSyntax(markdown);
  const byExactImage = new Map<string, MilkdownCabinetAssetImageRegistryEntry>();
  const bySource = new Map<string, MilkdownCabinetAssetImageRegistryEntry | "ambiguous">();
  for (const entry of registry) {
    byExactImage.set(createImageRegistryKey(entry.label, entry.source), entry);
    const existing = bySource.get(entry.source);
    bySource.set(entry.source, existing && existing.assetId !== entry.assetId ? "ambiguous" : entry);
  }
  const restored = markdown.replace(/!\[([^\]\n]*)\]\((data:image\/[a-z0-9.+-]+;base64,[a-z0-9+/=]+)\)/giu, (match, label: string, source: string) => {
    const entry = byExactImage.get(createImageRegistryKey(label, source));
    const fallback = bySource.get(source);
    const resolved = entry ?? (fallback === "ambiguous" ? undefined : fallback);
    if (!resolved) return match;
    const safeLabel = label.trim() || resolved.label || "첨부 이미지";
    return `![[asset:${resolved.assetId}|${safeLabel}]]`;
  });
  return restoreCabinetMarkdownSyntax(restored);
}

function createWikilinkTokens(
  input: MilkdownCabinetSyntaxPresentationInput,
): readonly MilkdownCabinetSyntaxToken[] {
  return findWikilinkDecorations(input.source).map((decoration) => {
    const resolution = input.resolveDocumentLabel(decoration.target);
    const displayLabel = decoration.label ?? resolution.label;
    return {
      kind: "wikilink",
      displayState: resolution.state,
      displayLabel,
      target: decoration.target,
      label: decoration.label,
      sourceText: decoration.text,
      sourceRange: decoration.range,
      userFacingMarkup: createSafeChipMarkup("문서", displayLabel, resolution.state),
    };
  });
}

function createAssetReferenceTokens(
  input: MilkdownCabinetSyntaxPresentationInput,
): readonly MilkdownCabinetSyntaxToken[] {
  return findAssetReferenceDecorations(input.source).map((decoration) => {
    const resolution = input.resolveAssetLabel(decoration.assetId);
    const displayLabel = resolution.state === "Resolved" ? resolution.label : "찾을 수 없는 첨부";
    return {
      kind: "asset_reference",
      displayState: resolution.state,
      displayLabel,
      assetId: decoration.assetId,
      label: decoration.label,
      sourceText: decoration.text,
      sourceRange: decoration.range,
      userFacingMarkup: createSafeChipMarkup("첨부", displayLabel, resolution.state),
    };
  });
}

function findSourceEditFallbacks(source: string): readonly MilkdownCabinetSyntaxFallback[] {
  return [
    ...findCalloutFallbacks(source),
    ...findRawHtmlFallbacks(source),
  ].sort((left, right) => left.sourceRange.start - right.sourceRange.start);
}

function findCalloutFallbacks(source: string): readonly MilkdownCabinetSyntaxFallback[] {
  const fallbacks: MilkdownCabinetSyntaxFallback[] = [];
  const pattern = /^>\s*\[![^\]\n]+\][^\n]*/gmu;
  let match: RegExpExecArray | null;
  while ((match = pattern.exec(source)) !== null) {
    fallbacks.push({
      reason: "callout",
      sourceRange: { start: match.index, end: match.index + match[0].length },
      action: "OpenSourceEditor",
      userFacingMarkup: createFallbackMarkup("콜아웃"),
    });
  }
  return fallbacks;
}

function findRawHtmlFallbacks(source: string): readonly MilkdownCabinetSyntaxFallback[] {
  const fallbacks: MilkdownCabinetSyntaxFallback[] = [];
  const pattern = /<[a-z][\s\S]*?>/giu;
  let match: RegExpExecArray | null;
  while ((match = pattern.exec(source)) !== null) {
    fallbacks.push({
      reason: "raw_html",
      sourceRange: { start: match.index, end: match.index + match[0].length },
      action: "OpenSourceEditor",
      userFacingMarkup: createFallbackMarkup("원문 블록"),
    });
  }
  return fallbacks;
}

function createSafeChipMarkup(
  category: "문서" | "첨부",
  label: string,
  state: MilkdownCabinetReferenceState,
): string {
  return `<span data-cabinet-chip="${category}" data-state="${state}">${escapeUserFacingText(label)}</span>`;
}

function createFallbackMarkup(label: string): string {
  return `<span data-cabinet-source-fallback="true">${escapeUserFacingText(label)} 지원되지 않는 블록</span>`;
}

function isSafeImageDataUrl(value: string | undefined): value is string {
  return typeof value === "string" && /^data:image\/[a-z0-9.+-]+;base64,[a-z0-9+/=]+$/iu.test(value);
}

function createAssetPlaceholderDataUrl(label: string): string {
  const escapedLabel = escapeSvgText(label);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="320" height="180" viewBox="0 0 320 180"><rect width="320" height="180" rx="12" fill="#f8fafc"/><rect x="12" y="12" width="296" height="156" rx="10" fill="none" stroke="#cbd5e1" stroke-width="2"/><text x="160" y="84" text-anchor="middle" font-family="system-ui, sans-serif" font-size="18" font-weight="700" fill="#0f172a">${escapedLabel}</text><text x="160" y="112" text-anchor="middle" font-family="system-ui, sans-serif" font-size="14" fill="#64748b">미리보기를 불러오는 중</text></svg>`;
  return `data:image/svg+xml;base64,${encodeBase64Utf8(svg)}`;
}

function createImageRegistryKey(label: string, source: string): string {
  return `${label.trim()}\u0000${source}`;
}

function encodeBase64Utf8(value: string): string {
  const bytes = new TextEncoder().encode(value);
  let binary = "";
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return globalThis.btoa(binary);
}

function escapeMarkdownImageAlt(value: string): string {
  return value.replace(/\\/gu, "\\\\").replace(/\]/gu, "\\]");
}

function escapeSvgText(value: string): string {
  return value
    .replace(/&/gu, "&amp;")
    .replace(/</gu, "&lt;")
    .replace(/>/gu, "&gt;");
}

function escapeUserFacingText(value: string): string {
  return value
    .replace(/&/gu, "&amp;")
    .replace(/</gu, "&lt;")
    .replace(/>/gu, "&gt;")
    .replace(/"/gu, "&quot;");
}
