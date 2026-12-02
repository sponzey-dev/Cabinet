export type TopologyViewerMode = "global" | "local" | "summary" | "canvas";

export interface TopologyViewerControls {
  readonly camera: boolean;
  readonly layout: boolean;
  readonly settings: boolean;
  readonly groups: boolean;
  readonly display: boolean;
  readonly forces: boolean;
  readonly timeline: boolean;
  readonly depth: boolean;
  readonly pagination: boolean;
}

export interface TopologyViewerCapability {
  readonly mode: TopologyViewerMode;
  readonly clickBehavior: "activate" | "select";
  readonly layoutBehavior: "force_directed" | "authored_geometry";
  readonly dragBehavior: "pin_topology" | "move_geometry" | "none";
  readonly contextMenu: boolean;
  readonly controls: TopologyViewerControls;
}

const NO_GRAPH_CONTROLS: TopologyViewerControls = Object.freeze({
  camera: false,
  layout: false,
  settings: false,
  groups: false,
  display: false,
  forces: false,
  timeline: false,
  depth: false,
  pagination: false,
});

const CAPABILITIES: Readonly<Record<TopologyViewerMode, TopologyViewerCapability>> = Object.freeze({
  global: capability("global", "activate", "force_directed", "pin_topology", {
    camera: true,
    layout: true,
    settings: true,
    groups: true,
    display: true,
    forces: true,
    timeline: true,
    depth: false,
    pagination: true,
  }),
  local: capability("local", "activate", "force_directed", "pin_topology", {
    camera: true,
    layout: true,
    settings: true,
    groups: true,
    display: true,
    forces: true,
    timeline: true,
    depth: true,
    pagination: false,
  }),
  summary: capability("summary", "activate", "force_directed", "none", NO_GRAPH_CONTROLS),
  canvas: capability("canvas", "select", "authored_geometry", "move_geometry", NO_GRAPH_CONTROLS),
});

export function createTopologyViewerCapability(mode: TopologyViewerMode): TopologyViewerCapability {
  return CAPABILITIES[mode];
}

export function validateTopologyViewerCapability(value: unknown): value is TopologyViewerCapability {
  if (!isRecord(value) || !isTopologyViewerMode(value.mode)) return false;
  const expected = CAPABILITIES[value.mode];
  if (
    value.clickBehavior !== expected.clickBehavior
    || value.layoutBehavior !== expected.layoutBehavior
    || value.dragBehavior !== expected.dragBehavior
    || value.contextMenu !== expected.contextMenu
    || !isRecord(value.controls)
  ) return false;
  return (Object.keys(expected.controls) as (keyof TopologyViewerControls)[])
    .every((key) => value.controls[key] === expected.controls[key]);
}

function capability(
  mode: TopologyViewerMode,
  clickBehavior: TopologyViewerCapability["clickBehavior"],
  layoutBehavior: TopologyViewerCapability["layoutBehavior"],
  dragBehavior: TopologyViewerCapability["dragBehavior"],
  controls: TopologyViewerControls,
): TopologyViewerCapability {
  return Object.freeze({
    mode,
    clickBehavior,
    layoutBehavior,
    dragBehavior,
    contextMenu: true,
    controls: Object.freeze({ ...controls }),
  });
}

function isTopologyViewerMode(value: unknown): value is TopologyViewerMode {
  return value === "global" || value === "local" || value === "summary" || value === "canvas";
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
