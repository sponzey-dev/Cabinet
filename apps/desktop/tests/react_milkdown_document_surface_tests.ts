import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import React from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { renderToStaticMarkup } from "react-dom/server";

import {
  ReactMilkdownDocumentSurface,
} from "../src/react_milkdown_document_surface.ts";
import type {
  MilkdownDocumentSurfaceAdapter,
} from "../src/milkdown_document_surface.ts";
import { createMilkdownTestDomRoot } from "./support/milkdown_roundtrip_support.ts";

test("React Milkdown surface host renders adapter state without exposing source chips or internal IDs", () => {
  const actions: string[] = [];
  const adapter = createFakeAdapter(actions);

  const markup = renderToStaticMarkup(React.createElement(ReactMilkdownDocumentSurface, { adapter, readOnly: false }));

  assert.match(markup, /data-editor-surface="milkdown"/);
  assert.match(markup, /data-editor-lifecycle="Ready"/);
  assert.match(markup, /aria-readonly="false"/);
  assert.doesNotMatch(markup, /data-cabinet-chip-kind|milkdown-cabinet-chip|대상 문서|설계 파일/);
  assert.doesNotMatch(markup, /원문에서 편집/);
  assert.doesNotMatch(markup, /\[\[Target|!\[\[asset:|asset-secret|doc-secret|\.md\b|\/Users\//u);
});

test("React Milkdown surface host does not render out-of-band Cabinet reference buttons", () => {
  const actions: string[] = [];
  const adapter = createFakeAdapter(actions);

  const rendered = ReactMilkdownDocumentSurface({ adapter, readOnly: false });
  const buttons = collectButtons(rendered);

  assert.equal(buttons.length, 0);
  assert.deepEqual(actions, []);
});

test("React Milkdown surface host renders safe export failure recovery", () => {
  const actions: string[] = [];
  const adapter = createFakeAdapter(actions, { lastExportStatus: "Failed" });

  const markup = renderToStaticMarkup(React.createElement(ReactMilkdownDocumentSurface, { adapter, readOnly: false }));
  const rendered = ReactMilkdownDocumentSurface({ adapter, readOnly: false });
  const recovery = collectButtons(rendered).find((button) => button.props["data-action"] === "open-source-recovery");

  assert.match(markup, /role="alert"/);
  assert.match(markup, /문서 원문을 안전하게 내보내지 못했습니다/);
  assert.match(markup, /현재 화면을 새로고침한 뒤 다시 저장해 주세요/);
  assert.doesNotMatch(markup, /doc-secret|asset-secret|\/Users|\.md\b|# Source|\[\[/u);
  assert.equal(recovery, undefined);
  assert.deepEqual(actions, []);
});

test("React Milkdown surface host remounts when the adapter changes", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const calls: string[] = [];
  const reactRoot = createRoot(root);
  const adapterA = createLifecycleFakeAdapter("a", calls);
  const adapterB = createLifecycleFakeAdapter("b", calls);

  try {
    flushSync(() => {
      reactRoot.render(React.createElement(ReactMilkdownDocumentSurface, { adapter: adapterA, readOnly: false }));
    });
    await waitForReactLifecycle();

    flushSync(() => {
      reactRoot.render(React.createElement(ReactMilkdownDocumentSurface, { adapter: adapterB, readOnly: false }));
    });
    await waitForReactLifecycle();

    flushSync(() => {
      reactRoot.unmount();
    });
    await waitForReactLifecycle();

    assert.deepEqual(calls, [
      "a:mount:runtime-mount",
      "a:destroy",
      "b:mount:runtime-mount",
      "b:destroy",
    ]);
  } finally {
    restore();
  }
});

test("React Milkdown surface host removes stale runtime DOM before mounting a replacement", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const reactRoot = createRoot(root);
  const adapterA = createDomAppendingAdapter("첫번째 런타임");
  const adapterB = createDomAppendingAdapter("두번째 런타임");

  try {
    flushSync(() => {
      reactRoot.render(React.createElement(ReactMilkdownDocumentSurface, { adapter: adapterA, readOnly: false }));
    });
    await waitForReactLifecycle();

    flushSync(() => {
      reactRoot.render(React.createElement(ReactMilkdownDocumentSurface, { adapter: adapterB, readOnly: false }));
    });
    await waitForReactLifecycle();

    const host = root.querySelector("[data-milkdown-host='runtime-mount']");
    assert.ok(host, "runtime host must exist");
    assert.equal(host.textContent, "두번째 런타임");
    assert.equal(host.childElementCount, 1);
    assert.equal(root.textContent?.includes("첫번째 런타임"), false);
  } finally {
    flushSync(() => {
      reactRoot.unmount();
    });
    await waitForReactLifecycle();
    restore();
  }
});

test("React Milkdown surface host applies body updates without remounting the adapter", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const reactRoot = createRoot(root);
  const calls: string[] = [];
  const adapter = createLifecycleFakeAdapter("stable", calls);

  try {
    flushSync(() => {
      reactRoot.render(React.createElement(ReactMilkdownDocumentSurface, { adapter, readOnly: false, body: "# 처음", revision: 1 }));
    });
    await waitForReactLifecycle();

    flushSync(() => {
      reactRoot.render(React.createElement(ReactMilkdownDocumentSurface, { adapter, readOnly: false, body: "# 변경", revision: 2 }));
    });
    await waitForReactLifecycle();

    assert.deepEqual(calls, [
      "stable:apply:# 처음:1",
      "stable:mount:runtime-mount",
      "stable:apply:# 변경:2",
    ]);
  } finally {
    flushSync(() => {
      reactRoot.unmount();
    });
    await waitForReactLifecycle();
    restore();
  }
});

test("React Milkdown surface host reflects read-only and destroyed lifecycle explicitly", () => {
  const adapter = createFakeAdapter([]);
  adapter.destroy();

  const markup = renderToStaticMarkup(React.createElement(ReactMilkdownDocumentSurface, { adapter, readOnly: true }));

  assert.match(markup, /data-editor-lifecycle="Destroyed"/);
  assert.match(markup, /aria-readonly="true"/);
});

test("React Milkdown surface host has no hidden provider configuration logging or external I/O", async () => {
  const source = await readFile(new URL("../src/react_milkdown_document_surface.ts", import.meta.url), "utf8");

  assert.doesNotMatch(source, /process\.env|getRuntimeConfig|localStorage|fetch\(|invoke\(|fs\.|readFile|writeFile/u);
  assert.doesNotMatch(source, /console\.(log|debug|info|warn|error)/u);
  assert.doesNotMatch(source, /createMilkdownDocumentSurfaceAdapter|@milkdown\/core|@milkdown\/prose/u);
});

function createFakeAdapter(
  actions: string[],
  overrides: Partial<Pick<MilkdownDocumentSurfaceAdapter, "lastExportStatus">> = {},
): MilkdownDocumentSurfaceAdapter {
  let lifecycleState: MilkdownDocumentSurfaceAdapter["lifecycleState"] = "Ready";
  return {
    surfaceKind: "milkdown",
    lastExportStatus: overrides.lastExportStatus ?? "NotRequested",
    currentBody: "[[Target|대상 문서]] ![[asset:asset-secret|설계 파일]]\n\n> [!NOTE]",
    currentRevision: 7,
    get lifecycleState() {
      return lifecycleState;
    },
    cabinetSyntaxPresentation: {
      tokens: [
        {
          kind: "wikilink",
          displayState: "Resolved",
          displayLabel: "대상 문서",
          target: "Target",
          label: "대상 문서",
          sourceText: "[[Target|대상 문서]]",
          sourceRange: { start: 0, end: 16 },
          userFacingMarkup: "<span>대상 문서</span>",
        },
        {
          kind: "asset_reference",
          displayState: "Resolved",
          displayLabel: "설계 파일",
          assetId: "asset-secret",
          label: "설계 파일",
          sourceText: "![[asset:asset-secret|설계 파일]]",
          sourceRange: { start: 17, end: 49 },
          userFacingMarkup: "<span>설계 파일</span>",
        },
      ],
      fallbacks: [
        {
          reason: "callout",
          sourceRange: { start: 51, end: 60 },
          action: "OpenSourceEditor",
          userFacingMarkup: "<button>원문에서 편집</button>",
        },
      ],
    },
    handleCabinetSyntaxAction(request) {
      actions.push(request.action);
      return { status: "Handled" };
    },
    openSourceEditorForRecovery() {
      actions.push("OpenSourceRecovery");
      return { status: "Handled" };
    },
    executeFormattingCommand(command) {
      return { status: "Handled", command };
    },
    async mount() {},
    exportMarkdown() {
      return this.currentBody;
    },
    applyMarkdownBody() {},
    focus() {},
    async destroy() {
      lifecycleState = "Destroyed";
    },
  };
}

function createLifecycleFakeAdapter(name: string, calls: string[]): MilkdownDocumentSurfaceAdapter {
  return {
    surfaceKind: "milkdown",
    lifecycleState: "Ready",
    lastExportStatus: "NotRequested",
    currentBody: "# 문서",
    currentRevision: 1,
    cabinetSyntaxPresentation: { tokens: [], fallbacks: [] },
    handleCabinetSyntaxAction() {
      return { status: "Handled" };
    },
    openSourceEditorForRecovery() {
      return { status: "Handled" };
    },
    executeFormattingCommand(command) {
      return { status: "Handled", command };
    },
    async mount(root: HTMLElement) {
      calls.push(`${name}:mount:${root.dataset.milkdownHost}`);
    },
    exportMarkdown() {
      return this.currentBody;
    },
    applyMarkdownBody(body, revision) {
      calls.push(`${name}:apply:${body}:${revision}`);
    },
    focus() {},
    async destroy() {
      calls.push(`${name}:destroy`);
    },
  };
}

function createDomAppendingAdapter(label: string): MilkdownDocumentSurfaceAdapter {
  return {
    surfaceKind: "milkdown",
    lifecycleState: "Ready",
    lastExportStatus: "NotRequested",
    currentBody: `# ${label}`,
    currentRevision: 1,
    cabinetSyntaxPresentation: { tokens: [], fallbacks: [] },
    handleCabinetSyntaxAction() {
      return { status: "Handled" };
    },
    openSourceEditorForRecovery() {
      return { status: "Handled" };
    },
    executeFormattingCommand(command) {
      return { status: "Handled", command };
    },
    async mount(root: HTMLElement) {
      const runtime = document.createElement("article");
      runtime.textContent = label;
      root.appendChild(runtime);
    },
    exportMarkdown() {
      return this.currentBody;
    },
    applyMarkdownBody() {},
    focus() {},
    async destroy() {},
  };
}

function waitForReactLifecycle(): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, 0);
  });
}

function collectButtons(element: React.ReactNode): React.ReactElement[] {
  if (!React.isValidElement(element)) return [];
  const current = element.type === "button" ? [element] : [];
  const children = React.Children.toArray(element.props.children);
  return [...current, ...children.flatMap((child) => collectButtons(child))];
}
