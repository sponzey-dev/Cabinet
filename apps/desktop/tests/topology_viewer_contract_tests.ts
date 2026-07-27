import assert from "node:assert/strict";
import test from "node:test";

import {
  createTopologyViewerCapability,
  validateTopologyViewerCapability,
} from "../src/topology_viewer_contract.ts";

test("global local and summary capabilities expose only supported graph controls", () => {
  const global = createTopologyViewerCapability("global");
  const local = createTopologyViewerCapability("local");
  const summary = createTopologyViewerCapability("summary");

  assert.deepEqual(global.controls, {
    camera: true,
    layout: true,
    settings: true,
    groups: true,
    display: true,
    forces: true,
    timeline: true,
    depth: false,
    pagination: true,
  });
  assert.equal(local.controls.depth, true);
  assert.equal(local.controls.pagination, false);
  assert.equal(summary.controls.settings, false);
  assert.equal(summary.controls.camera, false);
  assert.equal(summary.controls.layout, false);
  assert.equal(summary.clickBehavior, "activate");
});

test("canvas capability preserves editor selection and rejects graph-only controls", () => {
  const canvas = createTopologyViewerCapability("canvas");

  assert.equal(canvas.clickBehavior, "select");
  assert.equal(canvas.layoutBehavior, "authored_geometry");
  assert.deepEqual(canvas.controls, {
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
});

test("capability validator fails closed on contradictory mode contracts", () => {
  const global = createTopologyViewerCapability("global");
  assert.equal(validateTopologyViewerCapability(global), true);
  assert.equal(validateTopologyViewerCapability({
    ...global,
    mode: "canvas",
    clickBehavior: "activate",
  }), false);
});
