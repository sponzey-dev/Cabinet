import assert from "node:assert/strict";
import test from "node:test";

import {
  TOPOLOGY_VIEWER_REGISTRATIONS,
  topologyViewerModeFor,
  validateTopologyViewerRegistrations,
} from "../src/topology_viewer_registration.ts";

test("all current node viewers declare one compatible mode and rendering strategy", () => {
  assert.deepEqual(
    TOPOLOGY_VIEWER_REGISTRATIONS.map(({ viewerId, mode, rendering }) => ({ viewerId, mode, rendering })),
    [
      { viewerId: "global-graph", mode: "global", rendering: "shared_topology_host" },
      { viewerId: "document-local-graph", mode: "local", rendering: "shared_topology_host" },
      { viewerId: "home-summary", mode: "summary", rendering: "shared_topology_host" },
      { viewerId: "canvas", mode: "canvas", rendering: "authored_geometry" },
    ],
  );
  assert.deepEqual(validateTopologyViewerRegistrations(TOPOLOGY_VIEWER_REGISTRATIONS), []);
  assert.equal(topologyViewerModeFor("canvas"), "canvas");
});

test("viewer registration gate fails closed on duplicates and layout contradictions", () => {
  const global = TOPOLOGY_VIEWER_REGISTRATIONS[0]!;
  const issues = validateTopologyViewerRegistrations([
    global,
    global,
    { viewerId: "canvas", mode: "canvas", rendering: "shared_topology_host" },
  ]);

  assert.deepEqual(issues, [
    "TOPOLOGY_VIEWER_DUPLICATE:global-graph",
    "TOPOLOGY_VIEWER_RENDERING_CONTRADICTS_MODE:canvas",
  ]);
});
