export const MAX_GRAPH_TAG_COUNT = 64;
export const MAX_GRAPH_TAG_CHARS = 96;

export function isSafeGraphTagList(value: unknown): value is readonly string[] {
  if (!Array.isArray(value) || value.length > MAX_GRAPH_TAG_COUNT) return false;
  const seen = new Set<string>();
  return value.every((tag) => {
    if (typeof tag !== "string"
      || [...tag].length === 0
      || [...tag].length > MAX_GRAPH_TAG_CHARS
      || tag !== tag.toLowerCase()
      || !/^(?=.*\p{L})[\p{L}\p{N}_-]+(?:\/[\p{L}\p{N}_-]+)*$/u.test(tag)
      || seen.has(tag)) {
      return false;
    }
    seen.add(tag);
    return true;
  });
}
