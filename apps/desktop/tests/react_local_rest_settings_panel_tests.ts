import assert from "node:assert/strict";
import test from "node:test";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { ReactLocalRestSettingsPanel } from "../src/react_local_rest_settings_panel.ts";

test("local REST panel exposes explicit one-time endpoint and token copy actions", () => {
  const markup = renderToStaticMarkup(React.createElement(ReactLocalRestSettingsPanel, {
    state: { state: "running", endpoint: "http://127.0.0.1:43123", token: "a".repeat(32) },
    onEnable() {}, onRotate() {}, onDisable() {}, onClearToken() {}, onCopyEndpoint() {}, onCopyToken() {},
  }));
  assert.match(markup, /이 토큰은 지금 한 번만 표시됩니다/);
  assert.match(markup, /data-action="clear-local-rest-token"/);
  assert.match(markup, /data-action="rotate-local-rest-token"/);
  assert.match(markup, /data-action="copy-local-rest-endpoint"/);
  assert.match(markup, /data-action="copy-local-rest-token"/);
  assert.doesNotMatch(markup, /clipboard\.readText|navigator\.clipboard\.read/i);
});
