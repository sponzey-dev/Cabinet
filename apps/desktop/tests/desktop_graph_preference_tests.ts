import assert from "node:assert/strict";
import test from "node:test";

import {
  cameraPreferenceFromRenderer,
  createDefaultDesktopGraphPreference,
  graphModePreference,
  graphQueryPatchForModeTransition,
  graphQueryPatchFromPreference,
  parseDesktopGraphPreference,
  preferenceFromGraphQuery,
  rendererCameraFromPreference,
} from "../src/desktop_graph_preference.ts";

test("graph mode transition restores the destination query preference before applying explicit overrides", () => {
  const preference = createDefaultDesktopGraphPreference();
  const customized = preferenceFromGraphQuery(
    preference,
    "global",
    {
      depth: 2,
      direction: "incoming",
      includeUnresolved: false,
      includeAssets: true,
      showOrphans: false,
      existingDocumentsOnly: false,
    },
    preference.global.camera,
  );

  assert.deepEqual(
    graphQueryPatchForModeTransition(customized, "global", "local", { depth: 2 }),
    {
      depth: 2,
      direction: "both",
      includeUnresolved: true,
      includeAssets: true,
      showOrphans: true,
      existingDocumentsOnly: true,
    },
  );
  assert.deepEqual(
    graphQueryPatchForModeTransition(customized, "local", "local", { depth: 2 }),
    { depth: 2 },
  );
});

test("graph preference v6 defaults separate global and local mode settings at the Sigma camera center", () => {
  const value = createDefaultDesktopGraphPreference();
  const mode = {
    depth: 1,
    direction: "both",
    includeUnresolved: true,
    includeAssets: true,
    includeExternal: false,
    includeTags: false,
    showOrphans: true,
    existingDocumentsOnly: true,
    camera: { centerX: 0.5, centerY: 0.5, zoomPercent: 100 },
    groups: [],
    display: { arrows: true, labelFadePercent: 100, nodeScalePercent: 100, linkThicknessPercent: 100 },
    forces: { centerStrengthPercent: 100, repelStrengthPercent: 100, linkStrengthPercent: 100, linkDistancePercent: 100 },
  };
  assert.deepEqual(value, { schemaVersion: 6, global: mode, local: mode });
  assert.equal(Object.isFrozen(value), true);
  assert.equal(Object.isFrozen(value.global), true);
  assert.equal(Object.isFrozen(value.local.camera), true);
});

test("graph camera mapping is reversible and rejects unsafe renderer values", () => {
  const preference = { centerX: 0.25, centerY: 0.75, zoomPercent: 160 };
  const renderer = rendererCameraFromPreference(preference);
  assert.deepEqual(renderer, { x: 0.25, y: 0.75, ratio: 0.625 });
  assert.deepEqual(cameraPreferenceFromRenderer(renderer), preference);
  assert.equal(cameraPreferenceFromRenderer({ x: Number.NaN, y: 0.5, ratio: 1 }), undefined);
  assert.equal(cameraPreferenceFromRenderer({ x: 0.5, y: 0.5, ratio: 0.1 }), undefined);
});

test("graph preference parser accepts bounded v6 and rejects the whole unsafe value", () => {
  const defaults = createDefaultDesktopGraphPreference();
  const valid = parseDesktopGraphPreference({ ...defaults, global: {
    ...defaults.global,
    depth: 2,
    groups: [{ id: "work", query: "tag:work", color: "teal", priority: 0, enabled: true }],
  } });
  assert.equal(valid.valid, true);
  assert.equal(valid.preference.global.depth, 2);

  for (const invalid of [
    { ...valid.preference, schemaVersion: 7 },
    { ...valid.preference, global: { ...valid.preference.global, direction: "sideways" } },
    { ...valid.preference, global: { ...valid.preference.global, camera: { centerX: Number.NaN, centerY: 0, zoomPercent: 100 } } },
    { ...valid.preference, global: { ...valid.preference.global, groups: [{ id: "work", query: "tag:work", color: "#fff", priority: 0, enabled: true }] } },
    { ...valid.preference, global: { ...valid.preference.global, groups: [
      { id: "work", query: "tag:work", color: "teal", priority: 0, enabled: true },
      { id: "home", query: "tag:home", color: "blue", priority: 0, enabled: true },
    ] } },
  ]) {
    const parsed = parseDesktopGraphPreference(invalid);
    assert.equal(parsed.valid, false);
    assert.deepEqual(parsed.preference, createDefaultDesktopGraphPreference());
  }
});

test("graph preference migrates v1 through v5 into independent v6 mode copies", () => {
  const v3 = createDefaultDesktopGraphPreference();
  const legacyV3 = {
    ...v3,
    schemaVersion: 3,
    global: Object.fromEntries(Object.entries(v3.global)
      .filter(([key]) => !["showOrphans", "existingDocumentsOnly"].includes(key))),
    local: Object.fromEntries(Object.entries(v3.local)
      .filter(([key]) => !["showOrphans", "existingDocumentsOnly"].includes(key))),
  };
  const legacyV5AtBrokenDefault = {
    ...v3,
    schemaVersion: 5,
    global: { ...v3.global, camera: { centerX: 0, centerY: 0, zoomPercent: 100 } },
    local: { ...v3.local, camera: { centerX: 0, centerY: 0, zoomPercent: 100 } },
  };
  for (const legacy of [
    { schemaVersion: 1, depth: 1, direction: "both", includeUnresolved: true,
      includeAssets: true, camera: { centerX: 0, centerY: 0, zoomPercent: 100 } },
    { schemaVersion: 2, depth: 2, direction: "incoming", includeUnresolved: false,
      includeAssets: true, includeExternal: true, camera: { centerX: 12, centerY: 3, zoomPercent: 175 } },
    legacyV3,
    { ...v3, schemaVersion: 4 },
    legacyV5AtBrokenDefault,
  ]) {
    const parsed = parseDesktopGraphPreference(legacy);
    assert.equal(parsed.valid, true);
    assert.equal(parsed.preference.schemaVersion, 6);
    assert.deepEqual(parsed.preference.global, parsed.preference.local);
    assert.equal(parsed.preference.global.showOrphans, true);
    assert.equal(parsed.preference.global.existingDocumentsOnly, true);
    assert.equal(parsed.preference.global.includeTags, false);
  }
  const migratedV5 = parseDesktopGraphPreference(legacyV5AtBrokenDefault).preference;
  assert.deepEqual(migratedV5.global.camera, { centerX: 0.5, centerY: 0.5, zoomPercent: 100 });
  assert.deepEqual(migratedV5.local.camera, { centerX: 0.5, centerY: 0.5, zoomPercent: 100 });
});

test("graph preference v5 migration preserves a camera the user moved away from the broken default", () => {
  const current = createDefaultDesktopGraphPreference();
  const legacy = {
    ...current,
    schemaVersion: 5,
    global: { ...current.global, camera: { centerX: 0.25, centerY: 0.75, zoomPercent: 160 } },
  };

  const migrated = parseDesktopGraphPreference(legacy);

  assert.equal(migrated.valid, true);
  assert.deepEqual(migrated.preference.global.camera, { centerX: 0.25, centerY: 0.75, zoomPercent: 160 });
});

test("updating one graph mode preserves the other mode", () => {
  const initial = createDefaultDesktopGraphPreference();
  const updated = preferenceFromGraphQuery(
    initial,
    "local",
    {
      depth: 2,
      direction: "incoming",
      includeUnresolved: false,
      includeAssets: true,
      showOrphans: false,
      existingDocumentsOnly: false,
    },
    { centerX: 14, centerY: 8, zoomPercent: 125 },
    true,
  );
  assert.deepEqual(graphModePreference(updated, "global"), initial.global);
  assert.equal(graphModePreference(updated, "local").depth, 2);
  assert.equal(graphModePreference(updated, "local").includeExternal, true);
  assert.equal(graphModePreference(updated, "local").showOrphans, false);
  assert.equal(graphModePreference(updated, "global").showOrphans, true);
});

test("graph query projection carries authoritative global document filters", () => {
  const initial = createDefaultDesktopGraphPreference();
  const changed = {
    ...initial,
    global: { ...initial.global, showOrphans: false, existingDocumentsOnly: true },
  };
  assert.deepEqual(graphQueryPatchFromPreference(changed, "global"), {
    depth: 1,
    direction: "both",
    includeUnresolved: true,
    includeAssets: true,
    showOrphans: false,
    existingDocumentsOnly: true,
  });
});
