import assert from "node:assert/strict";
import test from "node:test";

import { createDefaultDesktopGraphPreference } from "../src/desktop_graph_preference.ts";
import {
  applyTopologyVisualPreference,
  createPreferredTopologyRendererModel,
  createTopologyForceUpdateScheduler,
} from "../src/topology_visual_preference.ts";

const MODEL = Object.freeze({
  nodes: Object.freeze([Object.freeze({
    key: "doc", title: "문서", kind: "document" as const, selected: false,
    center: false, canNavigate: true, emphasis: "normal" as const,
  })]),
  edges: Object.freeze([]),
});

test("visual preference maps bounded display and force percentages without vendor types", () => {
  const preference = createDefaultDesktopGraphPreference().global;
  const model = applyTopologyVisualPreference(MODEL, {
    ...preference,
    display: { ...preference.display, arrows: false, nodeScalePercent: 140 },
    forces: { ...preference.forces, repelStrengthPercent: 160 },
  });
  assert.deepEqual(model.appearance, {
    arrows: false, labelFadePercent: 100, nodeScalePercent: 140, linkThicknessPercent: 100,
  });
  assert.equal(model.forces?.repelStrengthPercent, 160);
});

test("preferred renderer model applies mode groups without changing topology", () => {
  const preference = {
    ...createDefaultDesktopGraphPreference().global,
    groups: [{ id: "design", query: "tag:지식", color: "teal" as const, priority: 0, enabled: true }],
  };
  const model = createPreferredTopologyRendererModel(
    [{
      identity: "doc", kind: "document", label: "문서", breadcrumbLabel: "",
      kindLabel: "문서", state: "resolved", canNavigate: true, tags: ["지식/설계"],
    }],
    [],
    undefined,
    undefined,
    preference,
  );
  assert.equal(model.nodes[0]?.groupColor, "teal");
  assert.deepEqual(model.nodes.map((node) => node.key), ["doc"]);
  assert.deepEqual(model.edges, []);
});

test("preferred renderer model applies the same tag toggle before group and renderer mapping", () => {
  const preference = {
    ...createDefaultDesktopGraphPreference().local,
    includeTags: true,
  };
  const model = createPreferredTopologyRendererModel(
    [{
      identity: "doc", kind: "document", label: "문서", breadcrumbLabel: "",
      kindLabel: "문서", state: "resolved", canNavigate: true, tags: ["cabinet"],
    }],
    [],
    undefined,
    "doc",
    preference,
  );
  assert.deepEqual(model.nodes.map((node) => [node.title, node.kind, node.canNavigate]), [
    ["문서", "document", true],
    ["#cabinet", "tag", false],
  ]);
  assert.deepEqual(model.edges.map((edge) => edge.kind), ["tag_relation"]);
});

test("force update scheduler coalesces latest value and cancels on dispose", () => {
  const scheduled: (() => void)[] = [];
  const applied: number[] = [];
  const scheduler = createTopologyForceUpdateScheduler({
    delayMs: 120,
    schedule(run) { scheduled.push(run); return scheduled.length - 1; },
    cancel(handle) { scheduled[handle as number] = () => {}; },
  });
  const defaults = createDefaultDesktopGraphPreference().global.forces;
  scheduler.queue({ ...defaults, repelStrengthPercent: 120 }, (forces) => applied.push(forces.repelStrengthPercent));
  scheduler.queue({ ...defaults, repelStrengthPercent: 180 }, (forces) => applied.push(forces.repelStrengthPercent));
  scheduled.forEach((run) => run());
  assert.deepEqual(applied, [180]);
  scheduler.dispose();
  scheduler.queue(defaults, () => applied.push(100));
  assert.deepEqual(applied, [180]);
});
