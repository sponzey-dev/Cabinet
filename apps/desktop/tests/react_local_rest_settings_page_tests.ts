import assert from "node:assert/strict";
import test from "node:test";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";

import { createDesktopLocalRestSettingsElement, ReactLocalRestSettingsNavigation } from "../src/react_local_rest_settings_page.ts";

test("Settings page exposes only the personal-local REST controls inside the common shell", () => {
  const markup = renderToStaticMarkup(createDesktopLocalRestSettingsElement({
    state: { state: "disabled" },
    routeActions: { Home() {}, Search() {}, Document() {}, Graph() {}, Canvas() {}, Assets() {}, Backup() {} },
    onEnable() {}, onRotate() {}, onDisable() {}, onClearToken() {}, onCopyEndpoint() {}, onCopyToken() {},
  }));

  assert.match(markup, /data-shell-route="Settings"/);
  assert.match(markup, /data-action="enable-local-rest"/);
  assert.doesNotMatch(markup, /data-action="(?:open-ai|toggle-theme)"/);
  assert.doesNotMatch(markup, /clipboard|copy/i);
});

test("Settings navigation entry opens only the local REST Settings route", () => {
  const markup = renderToStaticMarkup(React.createElement(ReactLocalRestSettingsNavigation, { onOpen() {} }));
  assert.match(markup, /data-action="open-settings"/);
  assert.doesNotMatch(markup, /(?:open-ai|toggle-theme)/);
});
