export function isOptionalGraphCreationTime(value: unknown): boolean {
  return value === undefined
    || (typeof value === "number" && Number.isSafeInteger(value) && value > 0);
}
