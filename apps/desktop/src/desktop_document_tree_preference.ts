export interface DesktopDocumentTreeGroup {
  readonly id: string;
  readonly label: string;
  readonly parentId?: string;
}

export interface DesktopDocumentTreePreference {
  readonly schemaVersion: 1;
  readonly groups: readonly DesktopDocumentTreeGroup[];
  readonly documentGroupIds: Readonly<Record<string, string>>;
}

export interface DesktopDocumentTreeStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

const STORAGE_KEY = "sponzey-cabinet.document-tree.v1";

export function createDefaultDesktopDocumentTreePreference(): DesktopDocumentTreePreference {
  return Object.freeze({ schemaVersion: 1, groups: Object.freeze([]), documentGroupIds: Object.freeze({}) });
}

export function loadDesktopDocumentTreePreference(storage: DesktopDocumentTreeStorage | undefined): DesktopDocumentTreePreference {
  if (!storage) return createDefaultDesktopDocumentTreePreference();
  try {
    return parseDesktopDocumentTreePreference(JSON.parse(storage.getItem(STORAGE_KEY) ?? "null"));
  } catch {
    return createDefaultDesktopDocumentTreePreference();
  }
}

export function saveDesktopDocumentTreePreference(storage: DesktopDocumentTreeStorage | undefined, preference: DesktopDocumentTreePreference): void {
  if (!storage) return;
  storage.setItem(STORAGE_KEY, JSON.stringify(preference));
}

export function addDesktopDocumentTreeGroup(
  preference: DesktopDocumentTreePreference,
  input: { readonly id: string; readonly label: string; readonly parentId?: string },
): DesktopDocumentTreePreference {
  const label = input.label.trim();
  const parentId = input.parentId?.trim() || undefined;
  if (
    !isValidGroupId(input.id)
    || !isValidGroupLabel(label)
    || preference.groups.some((group) => group.id === input.id)
    || (parentId && !preference.groups.some((group) => group.id === parentId))
    || preference.groups.some((group) => group.parentId === parentId && group.label === label)
  ) return preference;
  const group = parentId ? { id: input.id, label, parentId } : { id: input.id, label };
  return freezePreference([...preference.groups, Object.freeze(group)], preference.documentGroupIds);
}

export function removeDesktopDocumentTreeGroup(preference: DesktopDocumentTreePreference, groupId: string): DesktopDocumentTreePreference {
  const removedGroup = preference.groups.find((group) => group.id === groupId);
  if (!removedGroup) return preference;
  const groups = preference.groups
    .filter((group) => group.id !== groupId)
    .map((group) => group.parentId === groupId
      ? Object.freeze(removedGroup.parentId
          ? { ...group, parentId: removedGroup.parentId }
          : { id: group.id, label: group.label })
      : group);
  const documentGroupIds = Object.fromEntries(Object.entries(preference.documentGroupIds).flatMap(([documentId, assignedGroupId]) => {
    if (assignedGroupId !== groupId) return [[documentId, assignedGroupId]];
    return removedGroup.parentId ? [[documentId, removedGroup.parentId]] : [];
  }));
  return freezePreference(groups, documentGroupIds);
}

export function assignDesktopDocumentTreeGroup(
  preference: DesktopDocumentTreePreference,
  documentId: string,
  groupId: string | undefined,
): DesktopDocumentTreePreference {
  if (!isValidDocumentId(documentId)) return preference;
  if (groupId && !preference.groups.some((group) => group.id === groupId)) return preference;
  const documentGroupIds = { ...preference.documentGroupIds };
  if (groupId) documentGroupIds[documentId] = groupId;
  else delete documentGroupIds[documentId];
  return freezePreference(preference.groups, documentGroupIds);
}

function parseDesktopDocumentTreePreference(value: unknown): DesktopDocumentTreePreference {
  if (!value || typeof value !== "object") return createDefaultDesktopDocumentTreePreference();
  const candidate = value as { schemaVersion?: unknown; groups?: unknown; documentGroupIds?: unknown };
  if (candidate.schemaVersion !== 1 || !Array.isArray(candidate.groups) || !candidate.documentGroupIds || typeof candidate.documentGroupIds !== "object" || Array.isArray(candidate.documentGroupIds)) {
    return createDefaultDesktopDocumentTreePreference();
  }
  const rawGroups: DesktopDocumentTreeGroup[] = [];
  const groupIds = new Set<string>();
  for (const entry of candidate.groups) {
    if (!entry || typeof entry !== "object") continue;
    const group = entry as { id?: unknown; label?: unknown; parentId?: unknown };
    if (typeof group.id !== "string" || typeof group.label !== "string") continue;
    const label = group.label.trim();
    const parentId = typeof group.parentId === "string" && group.parentId.trim() ? group.parentId.trim() : undefined;
    if (!isValidGroupId(group.id) || !isValidGroupLabel(label) || groupIds.has(group.id)) continue;
    groupIds.add(group.id);
    rawGroups.push(Object.freeze(parentId ? { id: group.id, label, parentId } : { id: group.id, label }));
  }
  const rawGroupById = new Map(rawGroups.map((group) => [group.id, group]));
  const siblingLabels = new Set<string>();
  let groups = rawGroups.filter((group) => {
    if (group.parentId && (!rawGroupById.has(group.parentId) || hasGroupParentCycle(group.id, rawGroupById))) return false;
    const siblingKey = `${group.parentId ?? "<root>"}\u0000${group.label}`;
    if (siblingLabels.has(siblingKey)) return false;
    siblingLabels.add(siblingKey);
    return true;
  });
  let validGroupIds = new Set(groups.map((group) => group.id));
  while (groups.some((group) => group.parentId && !validGroupIds.has(group.parentId))) {
    groups = groups.filter((group) => !group.parentId || validGroupIds.has(group.parentId));
    validGroupIds = new Set(groups.map((group) => group.id));
  }
  const assignments: Record<string, string> = {};
  for (const [documentId, groupId] of Object.entries(candidate.documentGroupIds)) {
    if (isValidDocumentId(documentId) && typeof groupId === "string" && validGroupIds.has(groupId)) assignments[documentId] = groupId;
  }
  return freezePreference(groups, assignments);
}

function hasGroupParentCycle(groupId: string, groups: ReadonlyMap<string, DesktopDocumentTreeGroup>): boolean {
  const visited = new Set<string>([groupId]);
  let cursor = groups.get(groupId)?.parentId;
  while (cursor) {
    if (visited.has(cursor)) return true;
    visited.add(cursor);
    cursor = groups.get(cursor)?.parentId;
  }
  return false;
}

function freezePreference(groups: readonly DesktopDocumentTreeGroup[], documentGroupIds: Readonly<Record<string, string>>): DesktopDocumentTreePreference {
  return Object.freeze({ schemaVersion: 1, groups: Object.freeze([...groups]), documentGroupIds: Object.freeze({ ...documentGroupIds }) });
}

function isValidGroupId(value: string): boolean {
  return /^group-[a-z0-9-]{8,80}$/iu.test(value);
}

function isValidGroupLabel(value: string): boolean {
  return value.length > 0 && value.length <= 64 && !/[\\/\r\n]/u.test(value);
}

function isValidDocumentId(value: string): boolean {
  return value.trim().length > 0 && value.length <= 256;
}
