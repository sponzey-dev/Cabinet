import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";

import {
  ReactGraphSettingsPanel,
  resetDesktopGraphModePreference,
  updateDesktopGraphModePreference,
} from "../src/react_graph_settings_panel.ts";
import { createDefaultDesktopGraphPreference } from "../src/desktop_graph_preference.ts";

test("graph settings update and reset affect only the requested mode", () => {
  const initial = createDefaultDesktopGraphPreference();
  const changed = updateDesktopGraphModePreference(initial, "local", {
    display: { ...initial.local.display, nodeScalePercent: 140 },
    forces: { ...initial.local.forces, repelStrengthPercent: 160 },
  });
  assert.deepEqual(changed.global, initial.global);
  assert.equal(changed.local.display.nodeScalePercent, 140);
  assert.equal(changed.local.forces.repelStrengthPercent, 160);

  const reset = resetDesktopGraphModePreference(changed, "local");
  assert.deepEqual(reset.local, initial.local);
  assert.deepEqual(reset.global, changed.global);
});

test("graph settings panel preserves section order and accessible current values", () => {
  const preference = createDefaultDesktopGraphPreference();
  const markup = renderToStaticMarkup(React.createElement(ReactGraphSettingsPanel, {
    mode: "local",
    preference,
    initiallyOpen: true,
    onPreferenceChanged() {},
  }));
  const sections = ["필터", "그룹", "표시", "물리 효과"].map((label) => markup.indexOf(`>${label}<`));
  assert.ok(sections.every((index) => index >= 0));
  assert.deepEqual([...sections].sort((a, b) => a - b), sections);
  assert.match(markup, /role="dialog"/);
  assert.match(markup, /aria-label="지식 지도 설정"/);
  assert.match(markup, /data-setting="local-depth"/);
  assert.match(markup, /태그 노드/);
  assert.match(markup, /aria-valuenow="100"/);
  assert.match(markup, /data-action="reset-graph-settings"/);
});

test("global graph settings do not expose the local depth slot", () => {
  const markup = renderToStaticMarkup(React.createElement(ReactGraphSettingsPanel, {
    mode: "global",
    preference: createDefaultDesktopGraphPreference(),
    initiallyOpen: true,
    onPreferenceChanged() {},
  }));
  assert.doesNotMatch(markup, /data-setting="local-depth"/);
  assert.match(markup, /고아 문서 표시/);
  assert.match(markup, /현재 문서만/);
  assert.match(markup, /태그 노드/);
});

test("local graph settings do not claim unsupported global document filters", () => {
  const markup = renderToStaticMarkup(React.createElement(ReactGraphSettingsPanel, {
    mode: "local",
    preference: createDefaultDesktopGraphPreference(),
    initiallyOpen: true,
    onPreferenceChanged() {},
  }));
  assert.doesNotMatch(markup, /고아 문서 표시/);
  assert.doesNotMatch(markup, /현재 문서만/);
});

test("graph settings overlay does not participate in graph stage layout", async () => {
  const css = await readFile(new URL("../public/styles.css", import.meta.url), "utf8");
  assert.match(css, /\.graph-settings-panel[^{]*\{[^}]*position:\s*absolute/s);
  assert.match(css, /\.graph-settings-anchor[^{]*\{[^}]*position:\s*absolute/s);
});

test("graph settings stay inside narrow local stages and leave the remaining canvas interactive", async () => {
  const css = await readFile(new URL("../public/styles.css", import.meta.url), "utf8");
  const anchor = css.match(/\.graph-settings-anchor\s*\{([^}]*)\}/s)?.[1] ?? "";
  const panel = css.match(/\.graph-settings-panel\s*\{([^}]*)\}/s)?.[1] ?? "";

  assert.match(anchor, /right:\s*12px/);
  assert.match(anchor, /bottom:\s*12px/);
  assert.match(anchor, /pointer-events:\s*none/);
  assert.match(panel, /width:\s*min\(310px,\s*100%\)/);
  assert.match(panel, /height:\s*calc\(100%\s*-\s*38px\)/);
  assert.match(panel, /max-height:\s*calc\(100%\s*-\s*38px\)/);
  assert.match(panel, /box-sizing:\s*border-box/);
  assert.match(panel, /align-content:\s*start/);
  assert.match(panel, /overflow-y:\s*auto/);
  assert.match(panel, /overscroll-behavior:\s*contain/);
  assert.match(panel, /pointer-events:\s*auto/);
});
