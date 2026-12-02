import type { DesktopGraphModePreference } from "./desktop_graph_preference.ts";
import type { GraphDisplayNode } from "./graph_display_presenter.ts";
import { applyTopologyNodeGroups } from "./topology_group_policy.ts";
import { expandTopologyTagNodes } from "./topology_tag_node_projection.ts";
import {
  createTopologyRendererModel,
  type TopologyDisplayEdgeInput,
} from "./topology_visual_orchestrator.ts";
import type {
  TopologyLayoutForces,
  TopologyRendererModel,
} from "./topology_renderer_port.ts";

export function applyTopologyVisualPreference(
  model: TopologyRendererModel,
  preference: DesktopGraphModePreference,
): TopologyRendererModel {
  return Object.freeze({
    ...model,
    appearance: Object.freeze({ ...preference.display }),
    forces: Object.freeze({ ...preference.forces }),
  });
}

export function createPreferredTopologyRendererModel(
  nodes: readonly GraphDisplayNode[],
  edges: readonly TopologyDisplayEdgeInput[],
  selectedNodeId: string | undefined,
  centerNodeId: string | undefined,
  preference: DesktopGraphModePreference | undefined,
): TopologyRendererModel {
  const expanded = expandTopologyTagNodes(nodes, edges, preference?.includeTags === true);
  const grouped = preference ? applyTopologyNodeGroups(expanded.nodes, preference.groups) : expanded.nodes;
  const model = createTopologyRendererModel(grouped, expanded.edges, selectedNodeId, centerNodeId);
  return preference ? applyTopologyVisualPreference(model, preference) : model;
}

export interface TopologyForceUpdateScheduler {
  queue(forces: TopologyLayoutForces, apply: (forces: TopologyLayoutForces) => void): void;
  dispose(): void;
}

export function createTopologyForceUpdateScheduler(options: {
  readonly delayMs: number;
  readonly schedule: (run: () => void, delayMs: number) => unknown;
  readonly cancel: (handle: unknown) => void;
}): TopologyForceUpdateScheduler {
  let handle: unknown;
  let disposed = false;
  return Object.freeze({
    queue(forces, apply) {
      if (disposed) return;
      if (handle !== undefined) options.cancel(handle);
      handle = options.schedule(() => {
        if (disposed) return;
        handle = undefined;
        apply(forces);
      }, options.delayMs);
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      if (handle !== undefined) options.cancel(handle);
      handle = undefined;
    },
  });
}
