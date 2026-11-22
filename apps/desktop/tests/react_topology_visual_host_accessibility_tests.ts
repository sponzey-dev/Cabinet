import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";

import {
  ReactTopologyVisualHost,
  createTopologyContextActions,
  nextTopologySemanticFocus,
  resolveTopologyKeyboardCommand,
} from "../src/react_topology_visual_host.ts";

test("topology semantic focus policy wraps and handles Home End without DOM state", () => {
  const keys = ["one", "two", "three"];

  assert.equal(nextTopologySemanticFocus(keys, "one", "ArrowDown"), "two");
  assert.equal(nextTopologySemanticFocus(keys, "three", "ArrowDown"), "one");
  assert.equal(nextTopologySemanticFocus(keys, "one", "ArrowUp"), "three");
  assert.equal(nextTopologySemanticFocus(keys, "unknown", "ArrowDown"), "one");
  assert.equal(nextTopologySemanticFocus(keys, "two", "Home"), "one");
  assert.equal(nextTopologySemanticFocus(keys, "two", "End"), "three");
  assert.equal(nextTopologySemanticFocus([], undefined, "ArrowDown"), undefined);
});

test("topology keyboard command maps bounded zoom pan clear and context intents", () => {
  assert.deepEqual(resolveTopologyKeyboardCommand("+", false), { type: "Zoom", deltaPercent: 25 });
  assert.deepEqual(resolveTopologyKeyboardCommand("-", false), { type: "Zoom", deltaPercent: -25 });
  assert.deepEqual(resolveTopologyKeyboardCommand("ArrowLeft", false), { type: "Pan", delta: { x: -0.04, y: 0 } });
  assert.deepEqual(resolveTopologyKeyboardCommand("ArrowDown", true), { type: "Pan", delta: { x: 0, y: 0.12 } });
  assert.deepEqual(resolveTopologyKeyboardCommand("Escape", false), { type: "Clear" });
  assert.deepEqual(resolveTopologyKeyboardCommand("F10", true), { type: "Context" });
  assert.equal(resolveTopologyKeyboardCommand("Enter", false), undefined);
});

test("topology context action presenter exposes only executable safe actions", () => {
  const base = {
    identity: "opaque-node",
    label: "문서 제목",
    kind: "document" as const,
    kindLabel: "문서",
  };
  assert.deepEqual(
    createTopologyContextActions({ ...base, canNavigate: true }).map((action) => action.id),
    ["select", "open"],
  );
  assert.deepEqual(
    createTopologyContextActions({ ...base, kind: "unresolved_link", canNavigate: false }).map((action) => action.id),
    ["select"],
  );
});

test("topology semantic list exposes one roving tab stop and a safe selected summary", () => {
  const markup = renderToStaticMarkup(React.createElement(ReactTopologyVisualHost, {
    model: {
      nodes: [
        { key: "opaque-one", title: "Cabinet 개요", kind: "document", selected: false, center: true, canNavigate: true },
        { key: "opaque-two", title: "설계 결정", kind: "document", selected: true, center: false, canNavigate: true },
      ],
      edges: [{ key: "edge-secret", sourceKey: "opaque-one", targetKey: "opaque-two", kind: "document_link" }],
    },
    semanticNodes: [
      { identity: "opaque-one", label: "Cabinet 개요", kind: "document", kindLabel: "문서", canNavigate: true },
      { identity: "opaque-two", label: "설계 결정", kind: "document", kindLabel: "문서", canNavigate: true },
    ],
    onNodeSelected() {},
    onNodeActivated() {},
  }));

  assert.equal((markup.match(/data-action="select-graph-node"[^>]*tabindex="0"/g) ?? []).length, 1);
  assert.equal((markup.match(/data-action="select-graph-node"[^>]*tabindex="-1"/g) ?? []).length, 1);
  assert.equal((markup.match(/data-action="open-graph-document"[^>]*tabindex="-1"/g) ?? []).length, 2);
  assert.match(markup, /data-topology-keyboard-surface="enabled"[^>]*tabindex="0"/);
  assert.match(markup, /aria-label="지식 지도 탐색"/);
  assert.match(markup, /data-topology-semantic-edges="available"/);
  assert.match(markup, /data-edge-kind="document_link"/);
  assert.match(markup, /data-edge-source-id="opaque-one"/);
  assert.match(markup, /data-edge-target-id="opaque-two"/);
  assert.match(markup, />Cabinet 개요 → 설계 결정</);
  assert.match(markup, /class="topology-accessibility-summary"[^>]*>노드 2개, 연결 1개, 선택: 설계 결정</);
  assert.doesNotMatch(markup, />opaque-(?:one|two)</);
  assert.doesNotMatch(markup, />edge-secret</);
});

test("visible presentation tags have accessible labels and relations without document open actions", () => {
  const markup = renderToStaticMarkup(React.createElement(ReactTopologyVisualHost, {
    model: {
      nodes: [
        { key: "private-document", title: "태그 문서", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "normal" },
        { key: "private-tag", title: "#인수", kind: "tag", selected: false, center: false, canNavigate: false, emphasis: "normal" },
      ],
      edges: [{ key: "private-tag-edge", sourceKey: "private-document", targetKey: "private-tag", kind: "tag_relation", emphasis: "normal" }],
    },
    semanticNodes: [{ identity: "private-document", label: "태그 문서", kind: "document", kindLabel: "문서", canNavigate: true }],
    onNodeSelected() {}, onNodeActivated() {},
  }));

  assert.match(markup, /<strong>#인수<\/strong><small>태그<\/small>/u);
  assert.match(markup, />태그 문서 → #인수</u);
  assert.match(markup, /노드 2개, 연결 1개/u);
  assert.doesNotMatch(markup, /알 수 없는 항목|aria-label="#인수 열기"|>private-tag</u);
});

test("summary topology host exposes the shared surface without graph camera or layout controls", () => {
  const markup = renderToStaticMarkup(React.createElement(ReactTopologyVisualHost, {
    mode: "summary",
    initiallyPaused: true,
    model: {
      nodes: [{ key: "doc-one", title: "문서 하나", kind: "document", selected: false, center: false, canNavigate: true }],
      edges: [],
    },
    semanticNodes: [
      { identity: "doc-one", label: "문서 하나", kind: "document", kindLabel: "문서", canNavigate: true },
    ],
    onNodeSelected() {},
    onNodeActivated() {},
  }));

  assert.match(markup, /data-topology-viewer-mode="summary"/);
  assert.match(markup, /data-topology-keyboard-surface="enabled"/);
  assert.doesNotMatch(markup, /data-action="graph-(?:zoom|fit|reset|pause|resume|play)-/);
});

test("global topology host exposes accessible timeline controls without internal timestamps", () => {
  const markup = renderToStaticMarkup(React.createElement(ReactTopologyVisualHost, {
    model: {
      nodes: [
        { key: "old", title: "오래된 문서", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "normal" },
        { key: "new", title: "새 문서", kind: "document", selected: false, center: false, canNavigate: true, emphasis: "normal" },
      ],
      edges: [{ key: "edge", sourceKey: "old", targetKey: "new", kind: "document_link", emphasis: "normal" }],
    },
    semanticNodes: [
      { identity: "old", label: "오래된 문서", kind: "document", kindLabel: "문서", canNavigate: true, createdAtEpochMs: 100 },
      { identity: "new", label: "새 문서", kind: "document", kindLabel: "문서", canNavigate: true, createdAtEpochMs: 200 },
    ],
    onNodeSelected() {},
    onNodeActivated() {},
  }));

  assert.match(markup, /data-action="graph-play-timeline"/);
  assert.match(markup, /data-action="graph-reset-timeline"/);
  assert.match(markup, /class="graph-timeline-status"[^>]*aria-live="polite"/);
  assert.match(markup, /시간순 보기 준비/);
  assert.doesNotMatch(markup, />100<|>200</);
});

test("topology semantic controls preserve focus and selection in forced colors", async () => {
  const css = await readFile(new URL("../public/styles.css", import.meta.url), "utf8");
  assert.match(css, /@media\s*\(forced-colors:\s*active\)/);
  assert.match(css, /\.topology-semantic-list[^{]*\{[^}]*clip-path:\s*inset\(50%\)/s);
  assert.match(css, /\.topology-semantic-list button:focus-visible[^{]*\{[^}]*outline:/s);
  assert.match(css, /\.topology-semantic-list button\[aria-current="true"\][^{]*\{[^}]*border:/s);
  assert.match(css, /\.topology-semantic-edge-list[^{]*\{[^}]*clip-path:\s*inset\(50%\)/s);
  assert.match(css, /\.topology-node-context-menu[^{]*\{[^}]*position:\s*absolute/s);
});

test("topology host renders an accessible transient context menu contract", async () => {
  const source = await readFile(new URL("../src/react_topology_visual_host.ts", import.meta.url), "utf8");
  assert.match(source, /role:\s*"menu"/);
  assert.match(source, /role:\s*"menuitem"/);
  assert.match(source, /createTopologyContextActions\(contextNode\)/);
  assert.match(source, /setContextMenu\(undefined\)/);
  assert.match(source, /onContextMenu:\s*\(event\)\s*=>\s*event\.preventDefault\(\)/);
});

test("topology host keeps the resize handler in effect scope for route cleanup", async () => {
  const source = await readFile(new URL("../src/react_topology_visual_host.ts", import.meta.url), "utf8");

  assert.match(source, /const resize = \(\) => \{[\s\S]*?\};\s*const mountedModel/s);
  assert.match(source, /globalThis\.addEventListener\?\.\("resize", resize\)/u);
  assert.match(source, /globalThis\.removeEventListener\?\.\("resize", resize\)/u);
});

test("topology host hides provisional coordinates until the initial layout settles", async () => {
  const source = await readFile(new URL("../src/react_topology_visual_host.ts", import.meta.url), "utf8");
  const css = await readFile(new URL("../public/styles.css", import.meta.url), "utf8");

  assert.match(
    source,
    /onInitialLayoutSettled:\s*\(\)\s*=>\s*\{[^}]*setVisualState\("Ready"\)/u,
  );
  assert.match(
    css,
    /\.topology-visual-host\.state-initializing\s+\.topology-renderer-host\s*\{[^}]*visibility:\s*hidden/u,
  );
});
