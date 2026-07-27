import {
  createTopologyViewerCapability,
  type TopologyViewerMode,
} from "./topology_viewer_contract.ts";

export type TopologyViewerId =
  | "global-graph"
  | "document-local-graph"
  | "home-summary"
  | "canvas";

export interface TopologyViewerRegistration {
  readonly viewerId: TopologyViewerId;
  readonly mode: TopologyViewerMode;
  readonly rendering: "shared_topology_host" | "authored_geometry";
}

export const TOPOLOGY_VIEWER_REGISTRATIONS: readonly TopologyViewerRegistration[] = Object.freeze([
  registration("global-graph", "global", "shared_topology_host"),
  registration("document-local-graph", "local", "shared_topology_host"),
  registration("home-summary", "summary", "shared_topology_host"),
  registration("canvas", "canvas", "authored_geometry"),
]);

export function topologyViewerRegistrationFor(
  viewerId: TopologyViewerId,
): TopologyViewerRegistration {
  const found = TOPOLOGY_VIEWER_REGISTRATIONS.find((item) => item.viewerId === viewerId);
  if (!found) throw new Error("TOPOLOGY_VIEWER_NOT_REGISTERED");
  return found;
}

export function topologyViewerModeFor(viewerId: TopologyViewerId): TopologyViewerMode {
  return topologyViewerRegistrationFor(viewerId).mode;
}

export function validateTopologyViewerRegistrations(
  registrations: readonly TopologyViewerRegistration[],
): readonly string[] {
  const issues: string[] = [];
  const seen = new Set<string>();
  for (const item of registrations) {
    if (seen.has(item.viewerId)) issues.push(`TOPOLOGY_VIEWER_DUPLICATE:${item.viewerId}`);
    seen.add(item.viewerId);
    const capability = createTopologyViewerCapability(item.mode);
    const compatible = item.rendering === "authored_geometry"
      ? capability.layoutBehavior === "authored_geometry"
      : capability.layoutBehavior === "force_directed";
    if (!compatible) issues.push(`TOPOLOGY_VIEWER_RENDERING_CONTRADICTS_MODE:${item.viewerId}`);
  }
  return Object.freeze(issues);
}

function registration(
  viewerId: TopologyViewerId,
  mode: TopologyViewerMode,
  rendering: TopologyViewerRegistration["rendering"],
): TopologyViewerRegistration {
  return Object.freeze({ viewerId, mode, rendering });
}
