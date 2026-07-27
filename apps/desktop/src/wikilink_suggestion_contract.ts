export interface ActiveWikilinkQuery {
  readonly from: number;
  readonly to: number;
  readonly rawQuery: string;
  readonly normalizedQuery: string;
}

export interface ActiveWikilinkQueryInput {
  readonly source: string;
  readonly cursor: number;
  readonly readOnly?: boolean;
}

export interface DocumentLinkSuggestionSource {
  readonly documentHandle: string;
  readonly title: string;
  readonly contextLabel?: string;
}

export type DocumentLinkSuggestion =
  | {
      readonly documentHandle: string;
      readonly title: string;
      readonly contextLabel?: string;
      readonly availability: "Selectable";
      readonly insertionText: string;
    }
  | {
      readonly documentHandle: string;
      readonly title: string;
      readonly contextLabel?: string;
      readonly availability: "Ambiguous";
      readonly insertionText?: undefined;
    };

const DEFAULT_SUGGESTION_LIMIT = 8;

export function findActiveWikilinkQuery(
  input: ActiveWikilinkQueryInput,
): ActiveWikilinkQuery | undefined {
  if (input.readOnly || !Number.isInteger(input.cursor) || input.cursor < 0 || input.cursor > input.source.length) {
    return undefined;
  }
  const beforeCursor = input.source.slice(0, input.cursor);
  const open = beforeCursor.lastIndexOf("[[");
  if (open < 0 || open < currentLineStart(input.source, input.cursor)) return undefined;
  if (input.source[open - 1] === "!" || isEscaped(input.source, open)) return undefined;
  if (isInsideFencedCode(input.source, open) || isInsideInlineCode(input.source, open)) return undefined;

  const lineEnd = nextLineEnd(input.source, open);
  if (input.source.slice(open + 2, lineEnd).includes("]]")) return undefined;
  const rawQuery = input.source.slice(open + 2, input.cursor);
  if (/[\r\n[\]]/u.test(rawQuery)) return undefined;

  return Object.freeze({
    from: open,
    to: input.cursor,
    rawQuery,
    normalizedQuery: normalizeForMatch(rawQuery),
  });
}

export function rankDocumentLinkSuggestions(
  sources: readonly DocumentLinkSuggestionSource[],
  query: string,
  limit = DEFAULT_SUGGESTION_LIMIT,
): readonly DocumentLinkSuggestion[] {
  if (!Number.isInteger(limit) || limit < 1) return Object.freeze([]);
  const normalizedQuery = normalizeForMatch(query);
  const normalizedTitles = sources.map((source) => normalizeForMatch(source.title.trim()));
  const titleCounts = new Map<string, number>();
  for (const title of normalizedTitles) {
    if (title) titleCounts.set(title, (titleCounts.get(title) ?? 0) + 1);
  }

  const rankedIndexes: number[][] = [[], [], [], [], []];
  for (let index = 0; index < sources.length; index += 1) {
    const normalizedTitle = normalizedTitles[index]!;
    if (!normalizedTitle) continue;
    const rank = matchRank(normalizedTitle, normalizedQuery);
    if (rank === undefined || rankedIndexes[rank]!.length >= limit) continue;
    rankedIndexes[rank]!.push(index);
  }

  const candidates: DocumentLinkSuggestion[] = [];
  for (const indexes of rankedIndexes) {
    for (const index of indexes) {
      if (candidates.length >= limit) return Object.freeze(candidates);
      const source = sources[index]!;
      const title = source.title.trim();
      const normalizedTitle = normalizedTitles[index]!;
      const contextLabel = safeContextLabel(source.contextLabel);
      const ambiguous = (titleCounts.get(normalizedTitle) ?? 0) > 1
        || unsafeTarget(title, source.documentHandle);
      candidates.push(ambiguous
        ? Object.freeze({
            documentHandle: source.documentHandle,
            title,
            contextLabel,
            availability: "Ambiguous",
          })
        : Object.freeze({
            documentHandle: source.documentHandle,
            title,
            contextLabel,
            availability: "Selectable",
            insertionText: `[[${title}]]`,
          }));
    }
  }
  return Object.freeze(candidates);
}

function normalizeForMatch(value: string): string {
  return value.normalize("NFC").trim().toLocaleLowerCase("und");
}

function matchRank(title: string, query: string): number | undefined {
  if (!query) return 4;
  if (title === query) return 0;
  if (title.startsWith(query)) return 1;
  if (title.split(/\s+/u).some((token) => token.startsWith(query))) return 2;
  if (title.includes(query)) return 3;
  return undefined;
}

function unsafeTarget(title: string, documentHandle: string): boolean {
  return normalizeForMatch(title) === normalizeForMatch(documentHandle)
    || /[\r\n|]/u.test(title)
    || title.includes("[[")
    || title.includes("]]");
}

function safeContextLabel(value: string | undefined): string | undefined {
  const normalized = value?.trim();
  if (!normalized || /[/\\]/u.test(normalized) || /\.md(?:\s|$)/iu.test(normalized)) return undefined;
  return normalized;
}

function currentLineStart(source: string, cursor: number): number {
  return source.lastIndexOf("\n", Math.max(0, cursor - 1)) + 1;
}

function nextLineEnd(source: string, from: number): number {
  const end = source.indexOf("\n", from);
  return end < 0 ? source.length : end;
}

function isEscaped(source: string, index: number): boolean {
  let backslashes = 0;
  for (let cursor = index - 1; cursor >= 0 && source[cursor] === "\\"; cursor -= 1) {
    backslashes += 1;
  }
  return backslashes % 2 === 1;
}

function isInsideFencedCode(source: string, index: number): boolean {
  let activeFence: "`" | "~" | undefined;
  for (const line of source.slice(0, index).split("\n")) {
    const match = line.match(/^\s*(`{3,}|~{3,})/u);
    if (!match) continue;
    const marker = match[1]![0] as "`" | "~";
    if (!activeFence) activeFence = marker;
    else if (activeFence === marker) activeFence = undefined;
  }
  return activeFence !== undefined;
}

function isInsideInlineCode(source: string, index: number): boolean {
  const line = source.slice(currentLineStart(source, index), index);
  let delimiterCount = 0;
  for (let cursor = 0; cursor < line.length; cursor += 1) {
    if (line[cursor] !== "`" || isEscaped(line, cursor)) continue;
    delimiterCount += 1;
    while (line[cursor + 1] === "`") cursor += 1;
  }
  return delimiterCount % 2 === 1;
}
