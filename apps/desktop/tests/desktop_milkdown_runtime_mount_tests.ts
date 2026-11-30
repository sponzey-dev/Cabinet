import assert from "node:assert/strict";
import test from "node:test";

import {
  createMilkdownDocumentSurfaceAdapter,
  isMilkdownDocumentReplacementReady,
  requestMilkdownDocumentReplacement,
} from "../src/milkdown_document_surface.ts";
import {
  createMilkdownTestDomRoot,
} from "./support/milkdown_roundtrip_support.ts";

for (const runtime of ["default-crepe", "milkdown-core"] as const) {
  test(`${runtime} export and formatting preserve unchanged tags, escaped literals and callouts`, async () => {
    const { root, restore } = createMilkdownTestDomRoot();
    const { createDefaultDocumentEditorSurfaceAdapter } = await import("../src/document_editor_surface_factory.ts");
    const createAdapter = runtime === "default-crepe"
      ? createDefaultDocumentEditorSurfaceAdapter
      : createMilkdownDocumentSurfaceAdapter;
    const changes: string[] = [];
    const callout = "> [!NOTE]\n> 원문 폴백 검증";
    const source = `문서\n\n#인수/하위 #인수\n\n\\#리터럴\n\n${callout}\n\n끝`;
    const adapter = createAdapter({
      body: source, revision: 1, readOnly: false,
      onMarkdownChange(body) { changes.push(body); },
    });
    try {
      await adapter.mount(root);
      assert.equal(adapter.lifecycleState, "Ready");
      assert.equal(adapter.exportMarkdown().trimEnd(), source);
      assert.equal(adapter.executeFormattingCommand("table").status, "Handled");
      await waitForMilkdownListener();
      const exported = adapter.exportMarkdown();
      assert.match(exported, /\n#인수\/하위 #인수\n/u);
      assert.match(exported, /\n\\#리터럴\n/u);
      assert.ok(exported.includes(callout));
      assert.ok(changes.length > 0);
      for (const body of changes) {
        assert.match(body, /\n#인수\/하위 #인수\n/u);
        assert.match(body, /\n\\#리터럴\n/u);
        assert.ok(body.includes(callout));
      }
    } finally {
      await adapter.destroy();
      restore();
    }
  });
}

test("Milkdown adapter mounts runtime into an explicit DOM root and exports markdown", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const changes: Array<{ body: string; revision: number }> = [];
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "# 첫번째 문서\n\n초기 본문",
    revision: 4,
    readOnly: false,
    onMarkdownChange(body, revision) {
      changes.push({ body, revision });
    },
  });

  try {
    assert.equal(isMilkdownDocumentReplacementReady(root), false);
    await adapter.mount(root);

    assert.equal(adapter.lifecycleState, "Ready");
    assert.equal(root.getAttribute("data-milkdown-runtime-ready"), "true");
    assert.equal(isMilkdownDocumentReplacementReady(root), true);
    assert.match(root.textContent ?? "", /첫번째 문서/u);
    assert.match(adapter.exportMarkdown(), /# 첫번째 문서/u);
    assert.equal(adapter.currentRevision, 4);
    assert.deepEqual(changes, []);
  } finally {
    await adapter.destroy();
    assert.equal(isMilkdownDocumentReplacementReady(root), false);
    restore();
  }
});

test("Milkdown adapter does not expose Cabinet asset identity in mounted image UI", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "# 문서\n\n![[asset:asset-image|첨부 이미지]]",
    revision: 1,
    readOnly: false,
    onMarkdownChange() {},
    cabinetSyntax: {
      resolveDocumentLabel() {
        return { state: "Missing", label: "찾을 수 없는 문서" };
      },
      resolveAssetLabel() {
        return { state: "Resolved", label: "첨부 이미지" };
      },
      resolveAssetPreviewDataUrl() {
        return "data:image/png;base64,AA==";
      },
      actions: {
        onOpenDocument() {},
        onOpenAssetPreview() {},
        onOpenSourceEditor() {},
      },
    },
  });

  try {
    await adapter.mount(root);

    assert.equal(adapter.lifecycleState, "Ready");
    assert.doesNotMatch(root.textContent ?? "", /cabinet-asset|asset-image/u);
    assert.equal(root.querySelectorAll("img").length, 1);
    assert.equal(root.querySelectorAll("p").length, 1);
    assert.equal(adapter.exportMarkdown().trimEnd(), "# 문서\n\n![[asset:asset-image|첨부 이미지]]");
  } finally {
    await adapter.destroy();
    restore();
  }
});


test("Milkdown adapter applies external markdown to mounted runtime without hidden config", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const changes: string[] = [];
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "# 첫번째 문서\n\n초기 본문",
    revision: 1,
    readOnly: false,
    onMarkdownChange(body) {
      changes.push(body);
    },
  });

  try {
    await adapter.mount(root);
    adapter.applyMarkdownBody("# 바뀐 제목\n\n- [x] 완료", 2);
    await waitForMilkdownListener();

    assert.equal(adapter.lifecycleState, "Ready");
    assert.equal(adapter.currentBody, "# 바뀐 제목\n\n- [x] 완료");
    assert.equal(adapter.currentRevision, 2);
    assert.match(adapter.exportMarkdown(), /# 바뀐 제목/u);
    assert.match(adapter.exportMarkdown(), /[*-] \[x\] 완료/u);
    assert.deepEqual(changes, []);
  } finally {
    await adapter.destroy();
    restore();
  }
});

test("Milkdown runtime replacement event follows the user-input change boundary", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const changes: Array<{ body: string; revision: number }> = [];
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "# 처음",
    revision: 3,
    readOnly: false,
    onMarkdownChange(body, revision) {
      changes.push({ body, revision });
    },
  });

  try {
    await adapter.mount(root);
    requestMilkdownDocumentReplacement(root, "# 변경\n\n[[연결 문서]]");
    await waitForMilkdownListener();

    assert.equal(adapter.currentBody, "# 변경\n\n[[연결 문서]]");
    assert.equal(adapter.currentRevision, 4);
    assert.deepEqual(changes, [{ body: "# 변경\n\n[[연결 문서]]", revision: 4 }]);
  } finally {
    await adapter.destroy();
    restore();
  }
});

test("Milkdown replacement accepts a structurally valid cross-realm event", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const changes: string[] = [];
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "# 처음",
    revision: 1,
    readOnly: false,
    onMarkdownChange(body) {
      changes.push(body);
    },
  });

  try {
    await adapter.mount(root);
    root.dispatchEvent(Object.assign(new Event("cabinet:replace-milkdown-document"), {
      detail: { body: "# WebView 입력" },
    }));
    await waitForMilkdownListener();

    assert.equal(adapter.currentBody, "# WebView 입력");
    assert.deepEqual(changes, ["# WebView 입력"]);
  } finally {
    await adapter.destroy();
    restore();
  }
});

test("Milkdown adapter safely ignores mount and update after destroy", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "# 첫번째 문서",
    revision: 1,
    readOnly: false,
    onMarkdownChange() {},
  });

  try {
    await adapter.destroy();
    await adapter.mount(root);
    adapter.applyMarkdownBody("# 무시할 문서", 2);

    assert.equal(adapter.lifecycleState, "Destroyed");
    assert.equal(adapter.currentBody, "# 첫번째 문서");
    assert.equal(adapter.currentRevision, 1);
    assert.equal(adapter.exportMarkdown(), "# 첫번째 문서");
    assert.equal(root.getAttribute("data-milkdown-runtime-ready"), null);
  } finally {
    restore();
  }
});

test("Milkdown adapter executes mounted formatting commands and reports unmounted fallback", async () => {
  const unmounted = createMilkdownDocumentSurfaceAdapter({
    body: "# 첫번째 문서",
    revision: 1,
    readOnly: false,
    onMarkdownChange() {},
  });

  assert.equal(unmounted.executeFormattingCommand("table").status, "FallbackRequired");

  const { root, restore } = createMilkdownTestDomRoot();
  const changes: string[] = [];
  const mounted = createMilkdownDocumentSurfaceAdapter({
    body: "# 첫번째 문서\n\n본문",
    revision: 1,
    readOnly: false,
    onMarkdownChange(body) {
      changes.push(body);
    },
  });

  try {
    await mounted.mount(root);
    const wikilink = mounted.executeFormattingCommand("wikilink");
    const result = mounted.executeFormattingCommand("table");

    assert.equal(wikilink.status, "Handled");
    assert.equal(result.status, "Handled");
    assert.match(mounted.exportMarkdown(), /\[\[문서 제목\]\]/u);
    assert.match(mounted.exportMarkdown(), /\|  |/u);
    assert.equal(changes.length, 2);
    assert.match(changes[0] ?? "", /\[\[문서 제목\]\]/u);
    assert.match(changes[1] ?? "", /\|  |/u);
  } finally {
    await mounted.destroy();
    restore();
  }
});

function waitForMilkdownListener(): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, 260);
  });
}
