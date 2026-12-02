import type { TopologyNodeColorToken } from "./topology_renderer_port.ts";

export type DesktopGraphPreferenceMode = "global" | "local";
export type DesktopGraphDirection = "incoming" | "outgoing" | "both";
export type DesktopGraphGroupColor = TopologyNodeColorToken;

export interface DesktopGraphCameraPreference {
  readonly centerX: number;
  readonly centerY: number;
  readonly zoomPercent: number;
}

export interface DesktopGraphGroupPreference {
  readonly id: string;
  readonly query: string;
  readonly color: DesktopGraphGroupColor;
  readonly priority: number;
  readonly enabled: boolean;
}

export interface DesktopGraphModePreference {
  readonly depth: 1 | 2;
  readonly direction: DesktopGraphDirection;
  readonly includeUnresolved: boolean;
  readonly includeAssets: boolean;
  readonly includeExternal: boolean;
  readonly includeTags: boolean;
  readonly showOrphans: boolean;
  readonly existingDocumentsOnly: boolean;
  readonly camera: DesktopGraphCameraPreference;
  readonly groups: readonly DesktopGraphGroupPreference[];
  readonly display: Readonly<{
    readonly arrows: boolean;
    readonly labelFadePercent: number;
    readonly nodeScalePercent: number;
    readonly linkThicknessPercent: number;
  }>;
  readonly forces: Readonly<{
    readonly centerStrengthPercent: number;
    readonly repelStrengthPercent: number;
    readonly linkStrengthPercent: number;
    readonly linkDistancePercent: number;
  }>;
}

export interface DesktopGraphPreference {
  readonly schemaVersion: 6;
  readonly global: DesktopGraphModePreference;
  readonly local: DesktopGraphModePreference;
}

export interface DesktopGraphPreferenceParseResult {
  readonly valid: boolean;
  readonly preference: DesktopGraphPreference;
}

export type DesktopGraphQueryPreference = Pick<
  DesktopGraphModePreference,
  "depth" | "direction" | "includeUnresolved" | "includeAssets" | "showOrphans" | "existingDocumentsOnly"
>;

const MAX_CAMERA_COORDINATE = 1_000_000;
const MIN_ZOOM_PERCENT = 25;
const MAX_ZOOM_PERCENT = 400;
const GROUP_COLORS = new Set<DesktopGraphGroupColor>(["teal", "blue", "amber", "rose", "gray", "violet"]);

export function createDefaultDesktopGraphPreference(): DesktopGraphPreference {
  return Object.freeze({
    schemaVersion: 6,
    global: createDefaultModePreference(),
    local: createDefaultModePreference(),
  });
}

export function graphModePreference(
  preference: DesktopGraphPreference,
  mode: DesktopGraphPreferenceMode,
): DesktopGraphModePreference {
  return preference[mode];
}

export function parseDesktopGraphPreference(value: unknown): DesktopGraphPreferenceParseResult {
  const fallback = createDefaultDesktopGraphPreference();
  if (!isRecord(value)) return invalid(fallback);
  if (value.schemaVersion === 1 || value.schemaVersion === 2) {
    const migrated = parseLegacyMode(value);
    if (!migrated) return invalid(fallback);
    return valid(Object.freeze({ schemaVersion: 6, global: cloneMode(migrated), local: cloneMode(migrated) }));
  }
  const global = value.schemaVersion === 3
    ? parseV3Mode(value.global)
    : value.schemaVersion === 4
      ? parseV4Mode(value.global)
      : value.schemaVersion === 5 ? parseV5Mode(value.global) : parseMode(value.global);
  const local = value.schemaVersion === 3
    ? parseV3Mode(value.local)
    : value.schemaVersion === 4
      ? parseV4Mode(value.local)
      : value.schemaVersion === 5 ? parseV5Mode(value.local) : parseMode(value.local);
  if (![3, 4, 5, 6].includes(Number(value.schemaVersion))) return invalid(fallback);
  if (!global || !local) return invalid(fallback);
  return valid(Object.freeze({ schemaVersion: 6, global, local }));
}

export function graphQueryPatchFromPreference(
  preference: DesktopGraphPreference,
  mode: DesktopGraphPreferenceMode,
): DesktopGraphQueryPreference {
  const selected = preference[mode];
  return Object.freeze({
    depth: selected.depth,
    direction: selected.direction,
    includeUnresolved: selected.includeUnresolved,
    includeAssets: selected.includeAssets,
    showOrphans: selected.showOrphans,
    existingDocumentsOnly: selected.existingDocumentsOnly,
  });
}

export function graphQueryPatchForModeTransition<TPatch extends object>(
  preference: DesktopGraphPreference,
  currentMode: DesktopGraphPreferenceMode,
  requestedMode: DesktopGraphPreferenceMode,
  patch: TPatch,
): Readonly<TPatch & Partial<DesktopGraphQueryPreference>> {
  if (currentMode === requestedMode) return Object.freeze({ ...patch });
  return Object.freeze({
    ...graphQueryPatchFromPreference(preference, requestedMode),
    ...patch,
  }) as Readonly<TPatch & DesktopGraphQueryPreference>;
}

export function preferenceFromGraphQuery(
  preference: DesktopGraphPreference,
  mode: DesktopGraphPreferenceMode,
  query: DesktopGraphQueryPreference,
  camera: DesktopGraphCameraPreference,
  includeExternal = false,
): DesktopGraphPreference {
  const candidate = {
    ...preference,
    [mode]: { ...preference[mode], ...query, includeExternal, camera },
  };
  const parsed = parseDesktopGraphPreference(candidate);
  return parsed.valid ? parsed.preference : preference;
}

export function rendererCameraFromPreference(camera: DesktopGraphCameraPreference) {
  return Object.freeze({ x: camera.centerX, y: camera.centerY, ratio: 100 / camera.zoomPercent });
}

export function cameraPreferenceFromRenderer(
  camera: Readonly<{ readonly x: number; readonly y: number; readonly ratio: number }>,
): DesktopGraphCameraPreference | undefined {
  if (![camera.x, camera.y, camera.ratio].every(Number.isFinite) || camera.ratio <= 0) return undefined;
  const zoomPercent = 100 / camera.ratio;
  if (
    !boundedFinite(camera.x, -MAX_CAMERA_COORDINATE, MAX_CAMERA_COORDINATE)
    || !boundedFinite(camera.y, -MAX_CAMERA_COORDINATE, MAX_CAMERA_COORDINATE)
    || !boundedFinite(zoomPercent, MIN_ZOOM_PERCENT, MAX_ZOOM_PERCENT)
  ) return undefined;
  return Object.freeze({ centerX: camera.x, centerY: camera.y, zoomPercent });
}

function createDefaultModePreference(): DesktopGraphModePreference {
  return Object.freeze({
    depth: 1,
    direction: "both",
    includeUnresolved: true,
    includeAssets: true,
    includeExternal: false,
    includeTags: false,
    showOrphans: true,
    existingDocumentsOnly: true,
    camera: Object.freeze({ centerX: 0.5, centerY: 0.5, zoomPercent: 100 }),
    groups: Object.freeze([]),
    display: Object.freeze({
      arrows: true,
      labelFadePercent: 100,
      nodeScalePercent: 100,
      linkThicknessPercent: 100,
    }),
    forces: Object.freeze({
      centerStrengthPercent: 100,
      repelStrengthPercent: 100,
      linkStrengthPercent: 100,
      linkDistancePercent: 100,
    }),
  });
}

function parseLegacyMode(value: Record<string, unknown>): DesktopGraphModePreference | undefined {
  if (!isRecord(value.camera)) return undefined;
  const defaults = createDefaultModePreference();
  return normalizeLegacyCamera(parseMode({
    ...defaults,
    depth: value.depth,
    direction: value.direction,
    includeUnresolved: value.includeUnresolved,
    includeAssets: value.includeAssets,
    includeExternal: value.schemaVersion === 2 ? value.includeExternal : false,
    camera: value.camera,
  }));
}

function parseMode(value: unknown): DesktopGraphModePreference | undefined {
  if (!isRecord(value) || !isRecord(value.camera) || !isRecord(value.display) || !isRecord(value.forces)
    || !Array.isArray(value.groups)) return undefined;
  if (
    (value.depth !== 1 && value.depth !== 2)
    || !["incoming", "outgoing", "both"].includes(String(value.direction))
    || typeof value.includeUnresolved !== "boolean"
    || typeof value.includeAssets !== "boolean"
    || typeof value.includeExternal !== "boolean"
    || typeof value.includeTags !== "boolean"
    || typeof value.showOrphans !== "boolean"
    || typeof value.existingDocumentsOnly !== "boolean"
    || !boundedFinite(value.camera.centerX, -MAX_CAMERA_COORDINATE, MAX_CAMERA_COORDINATE)
    || !boundedFinite(value.camera.centerY, -MAX_CAMERA_COORDINATE, MAX_CAMERA_COORDINATE)
    || !boundedFinite(value.camera.zoomPercent, MIN_ZOOM_PERCENT, MAX_ZOOM_PERCENT)
    || typeof value.display.arrows !== "boolean"
    || !boundedFinite(value.display.labelFadePercent, 0, 200)
    || !boundedFinite(value.display.nodeScalePercent, 50, 200)
    || !boundedFinite(value.display.linkThicknessPercent, 25, 300)
    || !boundedFinite(value.forces.centerStrengthPercent, 0, 200)
    || !boundedFinite(value.forces.repelStrengthPercent, 0, 200)
    || !boundedFinite(value.forces.linkStrengthPercent, 0, 200)
    || !boundedFinite(value.forces.linkDistancePercent, 25, 300)
  ) return undefined;
  const groups = parseGroups(value.groups);
  if (!groups) return undefined;
  return Object.freeze({
    depth: value.depth,
    direction: value.direction as DesktopGraphDirection,
    includeUnresolved: value.includeUnresolved,
    includeAssets: value.includeAssets,
    includeExternal: value.includeExternal,
    includeTags: value.includeTags,
    showOrphans: value.showOrphans,
    existingDocumentsOnly: value.existingDocumentsOnly,
    camera: Object.freeze({
      centerX: value.camera.centerX,
      centerY: value.camera.centerY,
      zoomPercent: value.camera.zoomPercent,
    }),
    groups,
    display: Object.freeze({
      arrows: value.display.arrows,
      labelFadePercent: value.display.labelFadePercent,
      nodeScalePercent: value.display.nodeScalePercent,
      linkThicknessPercent: value.display.linkThicknessPercent,
    }),
    forces: Object.freeze({
      centerStrengthPercent: value.forces.centerStrengthPercent,
      repelStrengthPercent: value.forces.repelStrengthPercent,
      linkStrengthPercent: value.forces.linkStrengthPercent,
      linkDistancePercent: value.forces.linkDistancePercent,
    }),
  });
}

function parseV3Mode(value: unknown): DesktopGraphModePreference | undefined {
  if (!isRecord(value)) return undefined;
  return normalizeLegacyCamera(parseMode({
    ...value,
    showOrphans: true,
    existingDocumentsOnly: true,
    includeTags: false,
  }));
}

function parseV4Mode(value: unknown): DesktopGraphModePreference | undefined {
  if (!isRecord(value)) return undefined;
  return normalizeLegacyCamera(parseMode({ ...value, includeTags: false }));
}

function parseV5Mode(value: unknown): DesktopGraphModePreference | undefined {
  return normalizeLegacyCamera(parseMode(value));
}

function normalizeLegacyCamera(
  mode: DesktopGraphModePreference | undefined,
): DesktopGraphModePreference | undefined {
  if (!mode) return undefined;
  if (mode.camera.centerX !== 0 || mode.camera.centerY !== 0 || mode.camera.zoomPercent !== 100) {
    return mode;
  }
  return Object.freeze({
    ...mode,
    camera: Object.freeze({ centerX: 0.5, centerY: 0.5, zoomPercent: 100 }),
  });
}

function parseGroups(value: readonly unknown[]): readonly DesktopGraphGroupPreference[] | undefined {
  if (value.length > 32) return undefined;
  const priorities = new Set<number>();
  const groups: DesktopGraphGroupPreference[] = [];
  for (const item of value) {
    if (!isRecord(item)
      || typeof item.id !== "string" || !/^[a-z0-9][a-z0-9_-]{0,63}$/i.test(item.id)
      || typeof item.query !== "string" || item.query.length < 1 || item.query.length > 256
      || typeof item.color !== "string" || !GROUP_COLORS.has(item.color as DesktopGraphGroupColor)
      || !Number.isInteger(item.priority) || !boundedFinite(item.priority, 0, 999)
      || priorities.has(item.priority)
      || typeof item.enabled !== "boolean") return undefined;
    priorities.add(item.priority);
    groups.push(Object.freeze({
      id: item.id,
      query: item.query,
      color: item.color as DesktopGraphGroupColor,
      priority: item.priority,
      enabled: item.enabled,
    }));
  }
  return Object.freeze(groups);
}

function cloneMode(value: DesktopGraphModePreference): DesktopGraphModePreference {
  return parseMode(value) ?? createDefaultModePreference();
}

function valid(preference: DesktopGraphPreference): DesktopGraphPreferenceParseResult {
  return Object.freeze({ valid: true, preference });
}

function invalid(preference: DesktopGraphPreference): DesktopGraphPreferenceParseResult {
  return Object.freeze({ valid: false, preference });
}

function boundedFinite(value: unknown, minimum: number, maximum: number): value is number {
  return typeof value === "number" && Number.isFinite(value) && value >= minimum && value <= maximum;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
