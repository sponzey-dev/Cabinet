import assert from "node:assert/strict";
import test from "node:test";

import {
  createCrepeWikilinkSuggestionPlugin,
  createDocumentLinkSuggestionPopup,
  createWikilinkSuggestionCommit,
  readCrepeWikilinkSuggestionContext,
  type DocumentLinkSuggestionSnapshot,
} from "../src/crepe_wikilink_suggestion_plugin.ts";
import { restoreCabinetMarkdownSyntax } from "../src/milkdown_cabinet_syntax_contract.ts";
import { createMilkdownTestDomRoot } from "./support/milkdown_roundtrip_support.ts";

test("Crepe selection maps an unfinished wikilink to an absolute editor range", () => {
  assert.deepEqual(readCrepeWikilinkSuggestionContext({
    workspaceHandle: "workspace-1",
    documentHandle: "doc-1",
    blockText: "본문 [[캐비",
    cursorOffset: 7,
    blockStart: 12,
    selectionEmpty: true,
    readOnly: false,
    parentNodeType: "paragraph",
    activeMarkNames: [],
  }), {
    workspaceHandle: "workspace-1",
    documentHandle: "doc-1",
    from: 15,
    to: 19,
    normalizedQuery: "캐비",
  });
});

test("Crepe selection rejects code non-caret read-only completed asset and escaped contexts", () => {
  const base = {
    workspaceHandle: "workspace-1",
    documentHandle: "doc-1",
    blockText: "[[문서",
    cursorOffset: 4,
    blockStart: 1,
    selectionEmpty: true,
    readOnly: false,
    parentNodeType: "paragraph",
    activeMarkNames: [] as readonly string[],
  };
  assert.equal(readCrepeWikilinkSuggestionContext({ ...base, selectionEmpty: false }), undefined);
  assert.equal(readCrepeWikilinkSuggestionContext({ ...base, readOnly: true }), undefined);
  assert.equal(readCrepeWikilinkSuggestionContext({ ...base, parentNodeType: "code_block" }), undefined);
  assert.equal(readCrepeWikilinkSuggestionContext({ ...base, activeMarkNames: ["code_inline"] }), undefined);
  assert.equal(readCrepeWikilinkSuggestionContext({ ...base, blockText: "[[완성]]" }), undefined);
  assert.equal(readCrepeWikilinkSuggestionContext({ ...base, blockText: "![[asset", cursorOffset: 8 }), undefined);
  assert.equal(readCrepeWikilinkSuggestionContext({ ...base, blockText: "\\[[문서", cursorOffset: 5 }), undefined);
});

test("commit is produced only for the current ready selectable range", () => {
  const snapshot = readySnapshot();
  const context = snapshot.context!;

  assert.deepEqual(createWikilinkSuggestionCommit(snapshot, context), {
    from: 3,
    to: 7,
    insertionText: "[[캐비닛 설계]]",
  });
  assert.equal(
    createWikilinkSuggestionCommit(snapshot, { ...context, to: 8 }),
    undefined,
  );
  assert.equal(
    createWikilinkSuggestionCommit({ ...snapshot, status: "Loading" }, context),
    undefined,
  );
  assert.equal(
    createWikilinkSuggestionCommit({ ...snapshot, selectedIndex: 1 }, context),
    undefined,
  );
  assert.equal(createWikilinkSuggestionCommit({ ...snapshot, completeness: "BoundedMatchSet" }, context), undefined);
});

test("popup renders accessible safe candidates and pointer commit without moving editor focus", () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const selected: number[] = [];
  const committed: number[] = [];
  const popup = createDocumentLinkSuggestionPopup(root.ownerDocument, {
    onSelect(index) {
      selected.push(index);
    },
    onCommit(index) {
      committed.push(index);
    },
  });
  root.appendChild(popup.element);

  try {
    popup.render(readySnapshot(), { left: 120, top: 80 });
    const options = popup.element.querySelectorAll('[role="option"]');
    assert.equal(popup.element.hidden, false);
    assert.equal(popup.element.getAttribute("role"), "listbox");
    assert.equal(options.length, 2);
    assert.equal(options[0]?.getAttribute("aria-selected"), "true");
    assert.equal(options[1]?.getAttribute("aria-disabled"), "true");
    assert.match(popup.element.textContent ?? "", /캐비닛 설계/u);
    assert.match(popup.element.textContent ?? "", /프로젝트 › 설계/u);
    assert.doesNotMatch(popup.element.textContent ?? "", /doc-selectable|private|\.md/u);

    options[0]?.dispatchEvent(new window.MouseEvent("mousemove", { bubbles: true }));
    options[0]?.dispatchEvent(new window.MouseEvent("mousedown", { bubbles: true, cancelable: true }));
    assert.deepEqual(selected, [0, 0]);
    assert.deepEqual(committed, [0]);

    popup.render({ ...readySnapshot(), status: "Empty", candidates: [] }, { left: 0, top: 0 });
    assert.match(popup.element.textContent ?? "", /일치하는 문서가 없습니다/u);
    popup.destroy();
    assert.equal(root.contains(popup.element), false);
  } finally {
    restore();
  }
});

test("bounded recommendation windows explain that the title must be narrowed", () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const popup = createDocumentLinkSuggestionPopup(root.ownerDocument, { onSelect() {}, onCommit() {} });
  try {
    const snapshot = readySnapshot();
    popup.render({ ...snapshot, completeness: "BoundedMatchSet", selectedIndex: undefined,
      candidates: snapshot.candidates.map(candidate => ({ documentHandle: candidate.documentHandle, title: candidate.title, availability: "Ambiguous" })),
    }, { left: 0, top: 0 });
    assert.match(popup.element.textContent ?? "", /제목을 더 입력/u);
    assert.doesNotMatch(popup.element.textContent ?? "", /같은 제목의 문서가 여러 개/u);
    assert.ok([...popup.element.querySelectorAll('[role="option"]')].every(option => option.getAttribute("aria-disabled") === "true"));
  } finally { popup.destroy(); restore(); }
});

test("duplicate title guidance explains why suggestions cannot be selected", () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const popup = createDocumentLinkSuggestionPopup(root.ownerDocument, { onSelect() {}, onCommit() {} });
  try {
    const snapshot = readySnapshot();
    popup.render({ ...snapshot, completeness: "CompleteMatchSet", selectedIndex: undefined,
      candidates: snapshot.candidates.map(candidate => ({ documentHandle: candidate.documentHandle, title: "같은 제목", availability: "Ambiguous" })),
    }, { left: 0, top: 0 });
    const status = popup.element.querySelector('[role="status"]');
    assert.match(status?.textContent ?? "", /같은 제목.*선택할 수 없습니다/u);
    assert.equal(popup.element.querySelectorAll('[role="option"][aria-disabled="true"]').length, 2);
  } finally { popup.destroy(); restore(); }
});

test("Crepe runtime mounts and destroys one injected suggestion popup without querying on inactive text", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const { createCrepeDocumentSurfaceAdapter } = await import("../src/crepe_document_surface.ts");
  let queryCount = 0;
  let invalidationListener: (() => void) | undefined;
  let unsubscribeCount = 0;
  const adapter = createCrepeDocumentSurfaceAdapter({
    body: "# 문서\n\n일반 본문",
    documentId: "doc-current",
    revision: 1,
    readOnly: false,
    onMarkdownChange() {},
    documentLinkSuggestions: {
      workspaceHandle: "workspace-1",
      documentHandle: "doc-current",
      provider: {
        subscribeInvalidation(listener) {
          invalidationListener = listener;
          return () => {
            invalidationListener = undefined;
            unsubscribeCount += 1;
          };
        },
        async search(request) {
          queryCount += 1;
          return {
            requestGeneration: request.requestGeneration,
            completeness: "CompleteMatchSet",
            candidates: [],
          };
        },
      },
    },
  });

  try {
    await adapter.mount(root);
    assert.equal(adapter.lifecycleState, "Ready");
    assert.equal(root.querySelectorAll("#cabinet-document-link-suggestions").length, 1);
    assert.equal(queryCount, 0);
    await adapter.destroy();
    assert.equal(unsubscribeCount, 1);
    invalidationListener?.();
    assert.equal(queryCount, 0);
    assert.equal(root.querySelector("#cabinet-document-link-suggestions"), null);
  } finally {
    restore();
  }
});

test("Crepe runtime registers the shared Milkdown replacement input port", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const { createCrepeDocumentSurfaceAdapter } = await import("../src/crepe_document_surface.ts");
  const {
    isMilkdownDocumentReplacementReady,
    requestMilkdownDocumentReplacement,
  } = await import("../src/milkdown_document_surface.ts");
  const changes: string[] = [];
  const adapter = createCrepeDocumentSurfaceAdapter({
    body: "# 처음",
    revision: 2,
    readOnly: false,
    onMarkdownChange(body) {
      changes.push(body);
    },
  });

  try {
    assert.equal(isMilkdownDocumentReplacementReady(root), false);
    await adapter.mount(root);
    assert.equal(isMilkdownDocumentReplacementReady(root), true);
    requestMilkdownDocumentReplacement(root, "# Crepe 변경");
    await new Promise((resolve) => setTimeout(resolve, 260));

    assert.equal(adapter.currentBody, "# Crepe 변경");
    assert.equal(adapter.currentRevision, 3);
    assert.deepEqual(changes, ["# Crepe 변경"]);
    await adapter.destroy();
    assert.equal(isMilkdownDocumentReplacementReady(root), false);
  } finally {
    await adapter.destroy();
    restore();
  }
});

test("Crepe runtime commits one keyboard-selected candidate as canonical wikilink Markdown", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const { editorViewCtx } = await import("@milkdown/core");
  const { Crepe, CrepeFeature } = await import("@milkdown/crepe");
  const { TextSelection } = await import("@milkdown/prose/state");
  const { listenerCtx } = await import("@milkdown/plugin-listener");
  const requests: Array<{ readonly query: string; readonly documentHandle: string }> = [];
  const changes: string[] = [];
  const crepe = new Crepe({
    root,
    defaultValue: "# 현재 문서\n\n본문",
    features: {
      [CrepeFeature.AI]: false,
      [CrepeFeature.ImageBlock]: false,
      [CrepeFeature.TopBar]: false,
    },
  });
  crepe.editor.use(createCrepeWikilinkSuggestionPlugin({
    workspaceHandle: "workspace-1",
    documentHandle: "doc-current",
    readOnly: false,
    provider: {
      async search(request) {
        requests.push({
          query: request.normalizedQuery,
          documentHandle: request.currentDocumentHandle,
        });
        return {
          requestGeneration: request.requestGeneration,
          completeness: "CompleteMatchSet",
          candidates: [{
            documentHandle: "doc-cabinet",
            title: "캐비닛",
            availability: "Selectable",
            insertionText: "[[캐비닛]]",
          }],
        };
      },
    },
  }));
  crepe.editor.config((ctx) => {
    ctx.get(listenerCtx).markdownUpdated((_, markdown) => {
      changes.push(restoreCabinetMarkdownSyntax(markdown));
    });
  });

  try {
    await crepe.create();
    const view = crepe.editor.ctx.get(editorViewCtx);
    const end = TextSelection.atEnd(view.state.doc);
    view.dispatch(
      view.state.tr
        .setSelection(end)
        .insertText("[[캐"),
    );
    await waitFor(() =>
      root.querySelectorAll("#cabinet-document-link-suggestions [role='option']").length === 1,
    );
    const changesBeforeCommit = changes.length;

    view.dom.dispatchEvent(new window.KeyboardEvent("keydown", {
      key: "Enter",
      bubbles: true,
      cancelable: true,
    }));
    await waitFor(() =>
      restoreCabinetMarkdownSyntax(crepe.getMarkdown()).includes("[[캐비닛]]")
      && changes.length === changesBeforeCommit + 1,
    );

    assert.deepEqual(requests.at(-1), {
      query: "캐",
      documentHandle: "doc-current",
    });
    assert.equal(changes.length, changesBeforeCommit + 1);
    assert.match(changes.at(-1) ?? "", /\[\[캐비닛\]\]/u);
    assert.equal(
      root.querySelector<HTMLElement>("#cabinet-document-link-suggestions")?.hidden,
      true,
    );
    assert.equal(view.state.selection.empty, true);
    assert.equal(view.state.selection.from, view.state.selection.$from.end());
  } finally {
    await crepe.destroy();
    restore();
  }
});

test("Crepe runtime keeps Korean composition suggestions visible but prevents premature commit", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const { editorViewCtx } = await import("@milkdown/core");
  const { Crepe, CrepeFeature } = await import("@milkdown/crepe");
  const { TextSelection } = await import("@milkdown/prose/state");
  const { listenerCtx } = await import("@milkdown/plugin-listener");
  const requests: string[] = [];
  const changes: string[] = [];
  const crepe = new Crepe({
    root,
    defaultValue: "# 현재 문서\n\n본문",
    features: {
      [CrepeFeature.AI]: false,
      [CrepeFeature.ImageBlock]: false,
      [CrepeFeature.TopBar]: false,
    },
  });
  crepe.editor.use(createCrepeWikilinkSuggestionPlugin({
    workspaceHandle: "workspace-1",
    documentHandle: "doc-current",
    readOnly: false,
    provider: {
      async search(request) {
        requests.push(request.normalizedQuery);
        return {
          requestGeneration: request.requestGeneration,
          completeness: "CompleteMatchSet",
          candidates: [{
            documentHandle: "doc-cabinet",
            title: "인수 기준선",
            availability: "Selectable",
            insertionText: "[[인수 기준선]]",
          }],
        };
      },
    },
  }));
  crepe.editor.config((ctx) => {
    ctx.get(listenerCtx).markdownUpdated((_, markdown) => {
      changes.push(restoreCabinetMarkdownSyntax(markdown));
    });
  });

  try {
    await crepe.create();
    const view = crepe.editor.ctx.get(editorViewCtx);
    view.dispatch(view.state.tr.setSelection(TextSelection.atEnd(view.state.doc)));
    view.dom.dispatchEvent(new window.Event("compositionstart", { bubbles: true }));
    view.dispatch(view.state.tr.insertText("[[인"));
    await waitFor(() => root.querySelectorAll("#cabinet-document-link-suggestions [role='option']").length === 1);
    const popup = root.querySelector<HTMLElement>("#cabinet-document-link-suggestions")!;
    assert.equal(popup.hidden, false);
    assert.match(popup.textContent ?? "", /한글 입력 중/u);
    assert.equal(popup.querySelector("[role='option']")?.getAttribute("aria-disabled"), "true");
    assert.equal(view.dom.getAttribute("aria-expanded"), "true");
    const cursor = view.state.selection.from;
    view.dispatch(view.state.tr.delete(cursor - 3, cursor));
    await waitFor(() => popup.hidden);
    view.dispatch(view.state.tr.insertText("[[인"));
    await waitFor(() => requests.length === 2 && !popup.hidden);
    view.dispatch(view.state.tr.insertText("수"));
    await waitFor(() => requests.includes("인수"));
    popup.querySelector<HTMLElement>("[role='option']")?.dispatchEvent(new window.MouseEvent("mousedown", { bubbles: true, cancelable: true }));
    view.dom.dispatchEvent(new window.KeyboardEvent("keydown", {
      key: "Enter",
      bubbles: true,
      cancelable: true,
    }));
    await Promise.resolve();
    assert.deepEqual(requests, ["인", "인", "인수"]);
    assert.match(
      restoreCabinetMarkdownSyntax(crepe.getMarkdown()).trimEnd(),
      /\[\[인수$/u,
    );

    view.dom.dispatchEvent(new window.Event("compositionend", { bubbles: true }));
    await waitFor(() =>
      root.querySelectorAll("#cabinet-document-link-suggestions [role='option']").length === 1,
    );
    await waitFor(() => popup.querySelector("[role='option']")?.getAttribute("aria-disabled") === "false");
    assert.deepEqual(requests, ["인", "인", "인수", "인수"]);
    const changesBeforeCommit = changes.length;

    root
      .querySelector<HTMLElement>("#cabinet-document-link-suggestions [role='option']")
      ?.dispatchEvent(new window.MouseEvent("mousedown", {
        bubbles: true,
        cancelable: true,
      }));
    await waitFor(() =>
      restoreCabinetMarkdownSyntax(crepe.getMarkdown()).includes("[[인수 기준선]]")
      && changes.length === changesBeforeCommit + 1,
    );
    assert.equal(changes.length, changesBeforeCommit + 1);
    assert.match(changes.at(-1) ?? "", /\[\[인수 기준선\]\]/u);
  } finally {
    await crepe.destroy();
    restore();
  }
});

test("Crepe runtime coalesces resize and scroll popup reposition without requerying", async () => {
  const { root, restore } = createMilkdownTestDomRoot();
  const { editorViewCtx } = await import("@milkdown/core");
  const { Crepe, CrepeFeature } = await import("@milkdown/crepe");
  const { TextSelection } = await import("@milkdown/prose/state");
  let queryCount = 0;
  let coordinateReads = 0;
  const crepe = new Crepe({
    root,
    defaultValue: "# 현재 문서\n\n본문",
    features: {
      [CrepeFeature.AI]: false,
      [CrepeFeature.ImageBlock]: false,
      [CrepeFeature.TopBar]: false,
    },
  });
  crepe.editor.use(createCrepeWikilinkSuggestionPlugin({
    workspaceHandle: "workspace-1",
    documentHandle: "doc-current",
    readOnly: false,
    provider: {
      async search(request) {
        queryCount += 1;
        return {
          requestGeneration: request.requestGeneration,
          completeness: "CompleteMatchSet",
          candidates: [{
            documentHandle: "doc-cabinet",
            title: "캐비닛",
            availability: "Selectable",
            insertionText: "[[캐비닛]]",
          }],
        };
      },
    },
  }));

  try {
    await crepe.create();
    const view = crepe.editor.ctx.get(editorViewCtx);
    Object.defineProperty(view, "coordsAtPos", {
      configurable: true,
      value() {
        coordinateReads += 1;
        return { top: 10, bottom: 20, left: 30, right: 30 };
      },
    });
    view.dispatch(
      view.state.tr
        .setSelection(TextSelection.atEnd(view.state.doc))
        .insertText("[[캐"),
    );
    await waitFor(() =>
      root.querySelectorAll("#cabinet-document-link-suggestions [role='option']").length === 1,
    );
    const readsBeforeViewportChange = coordinateReads;

    window.dispatchEvent(new window.Event("resize"));
    window.dispatchEvent(new window.Event("resize"));
    document.dispatchEvent(new window.Event("scroll", { bubbles: true }));
    document.dispatchEvent(new window.Event("scroll", { bubbles: true }));
    await waitFor(() => coordinateReads === readsBeforeViewportChange + 1);
    await new Promise((resolve) => setTimeout(resolve, 20));

    assert.equal(coordinateReads, readsBeforeViewportChange + 1);
    assert.equal(queryCount, 1);
    assert.equal(
      root.querySelector<HTMLElement>("#cabinet-document-link-suggestions")?.hidden,
      false,
    );

    await crepe.destroy();
    const readsAfterDestroy = coordinateReads;
    window.dispatchEvent(new window.Event("resize"));
    document.dispatchEvent(new window.Event("scroll", { bubbles: true }));
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.equal(coordinateReads, readsAfterDestroy);
  } finally {
    if (crepe.editor.status !== "Destroyed") await crepe.destroy();
    restore();
  }
});

function readySnapshot(): DocumentLinkSuggestionSnapshot {
  return {
    status: "Ready",
    requestGeneration: 4,
    context: {
      workspaceHandle: "workspace-1",
      documentHandle: "doc-current",
      from: 3,
      to: 7,
      normalizedQuery: "캐비",
    },
    completeness: "CompleteMatchSet",
    selectedIndex: 0,
    candidates: [
      {
        documentHandle: "doc-selectable",
        title: "캐비닛 설계",
        contextLabel: "프로젝트 › 설계",
        availability: "Selectable",
        insertionText: "[[캐비닛 설계]]",
      },
      {
        documentHandle: "doc-ambiguous",
        title: "중복 제목",
        availability: "Ambiguous",
      },
    ],
  };
}

async function waitFor(predicate: () => boolean, timeoutMs = 1_000): Promise<void> {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (predicate()) return;
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
  assert.fail("timed out waiting for Crepe runtime state");
}
