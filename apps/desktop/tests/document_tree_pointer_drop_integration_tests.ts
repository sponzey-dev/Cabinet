import assert from "node:assert/strict";
import test from "node:test";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Window } from "happy-dom";

import { KO_KR_MESSAGES } from "../src/ko_kr_catalog.ts";
import { createWorkspaceShellElement } from "../src/react_workspace_shell.ts";
import { createWorkspaceShellModel } from "../src/workspace_shell_contract.ts";

const routes = ["Home", "Search", "Document", "Graph", "Canvas", "Assets", "Backup"] as const;

test("document tree pointer gesture drops a document on a folder and back on root", async () => {
  const window = new Window();
  const restoreGlobals = installWindowGlobals(window);
  const container = window.document.createElement("div");
  window.document.body.append(container);
  const moves: Array<{ documentKey: string; groupId: string | undefined }> = [];
  const root = createRoot(container);

  try {
    function DocumentTreeHarness(): React.ReactElement {
      const [groupId, setGroupId] = React.useState<string | undefined>(undefined);
      return createWorkspaceShellElement({
        model: createWorkspaceShellModel({ route: "Document", availableActions: routes, messages: KO_KR_MESSAGES }),
        messages: KO_KR_MESSAGES,
        routeActions: {},
        documentGroups: [
          { id: "group-projects", label: "프로젝트" },
          { id: "group-cabinetx", label: "Cabinet", parentId: "group-projects" },
        ],
        documentShortcuts: [{
          label: "기획 문서",
          documentKey: "document-1",
          documentGroupId: groupId,
          onOpen() {},
        }],
        onMoveDocumentToGroup(documentKey, nextGroupId) {
          moves.push({ documentKey, groupId: nextGroupId });
          setGroupId(nextGroupId);
        },
        content: React.createElement("section", null, "editor"),
      });
    }

    await act(async () => {
      root.render(React.createElement(DocumentTreeHarness));
    });

    let documentButton = requiredElement<HTMLElement>(container, '[data-action="open-sidebar-document"]');
    const groupTarget = requiredElement<HTMLElement>(container, '[data-document-tree-drop-group="Cabinet"]');
    await beginPointerDrag(window, documentButton);
    const preview = requiredElement<HTMLElement>(window.document.body, ".document-tree-drag-preview");
    assert.equal(preview.textContent, "기획 문서");
    assert.equal(preview.getAttribute("aria-hidden"), "true");
    await finishPointerDrag(window, groupTarget);
    assert.deepEqual(moves, [{ documentKey: "document-1", groupId: "group-cabinetx" }]);
    assert.equal(window.document.querySelector(".document-tree-drag-preview"), null);
    documentButton = requiredElement<HTMLElement>(container, '[data-action="open-sidebar-document"]');
    assert.equal(documentButton.closest<HTMLElement>("[data-document-tree-drop-group]")?.dataset.documentTreeDropGroup, "Cabinet");

    const rootTarget = requiredElement<HTMLElement>(container, ".sidebar-document-tree");
    await beginPointerDrag(window, documentButton);
    await finishPointerDrag(window, rootTarget);
    assert.deepEqual(moves, [
      { documentKey: "document-1", groupId: "group-cabinetx" },
      { documentKey: "document-1", groupId: undefined },
    ]);
    documentButton = requiredElement<HTMLElement>(container, '[data-action="open-sidebar-document"]');
    assert.equal(documentButton.closest("[data-document-tree-drop-group]"), null);
  } finally {
    await act(async () => root.unmount());
    restoreGlobals();
    await window.close();
  }
});

test("document tree opens a parent-scoped nested folder dialog", async () => {
  const window = new Window();
  const restoreGlobals = installWindowGlobals(window);
  const container = window.document.createElement("div");
  window.document.body.append(container);
  const root = createRoot(container);

  try {
    function NestedFolderHarness(): React.ReactElement {
      const [groups] = React.useState([
        { id: "group-projects", label: "프로젝트" },
      ]);
      return createWorkspaceShellElement({
        model: createWorkspaceShellModel({ route: "Document", availableActions: routes, messages: KO_KR_MESSAGES }),
        messages: KO_KR_MESSAGES,
        routeActions: {},
        documentGroups: groups,
        documentShortcuts: [],
        onCreateDocumentGroup() {},
        content: React.createElement("section", null, "editor"),
      });
    }

    await act(async () => root.render(React.createElement(NestedFolderHarness)));
    const addChild = requiredElement<HTMLElement>(container, '[data-action="create-child-document-group"]');
    await act(async () => addChild.dispatchEvent(new window.MouseEvent("click", { bubbles: true })));

    const dialog = requiredElement<HTMLFormElement>(container, ".document-tree-group-dialog");
    const input = requiredElement<HTMLInputElement>(dialog, "input");
    assert.match(dialog.textContent ?? "", /하위 폴더 만들기/);
    assert.match(dialog.textContent ?? "", /프로젝트 폴더 안에 생성합니다/);
    assert.equal(input.maxLength, 64);
    assert.ok(dialog.querySelector('[data-action="confirm-create-child-document-group"]'));
  } finally {
    await act(async () => root.unmount());
    restoreGlobals();
    await window.close();
  }
});

async function beginPointerDrag(window: Window, source: HTMLElement): Promise<void> {
  await act(async () => {
    source.dispatchEvent(new window.PointerEvent("pointerdown", {
      bubbles: true,
      button: 0,
      clientX: 4,
      clientY: 4,
    }));
  });
  await act(async () => {
    window.dispatchEvent(new window.PointerEvent("pointermove", {
      bubbles: true,
      clientX: 24,
      clientY: 24,
    }));
  });
}

async function finishPointerDrag(window: Window, target: HTMLElement): Promise<void> {
  await act(async () => {
    target.dispatchEvent(new window.PointerEvent("pointerup", {
      bubbles: true,
      button: 0,
      clientX: 24,
      clientY: 24,
    }));
  });
}

function requiredElement<T extends Element>(container: Element, selector: string): T {
  const element = container.querySelector<T>(selector);
  assert.ok(element, `Expected ${selector} to exist`);
  return element;
}

function installWindowGlobals(window: Window): () => void {
  const values: Readonly<Record<string, unknown>> = {
    window,
    document: window.document,
    navigator: window.navigator,
    Element: window.Element,
    HTMLElement: window.HTMLElement,
    HTMLInputElement: window.HTMLInputElement,
    HTMLFormElement: window.HTMLFormElement,
    Node: window.Node,
    Event: window.Event,
    InputEvent: window.InputEvent,
    MouseEvent: window.MouseEvent,
    PointerEvent: window.PointerEvent,
    addEventListener: window.addEventListener.bind(window),
    removeEventListener: window.removeEventListener.bind(window),
    IS_REACT_ACT_ENVIRONMENT: true,
  };
  const descriptors = new Map<string, PropertyDescriptor | undefined>();
  for (const [key, value] of Object.entries(values)) {
    descriptors.set(key, Object.getOwnPropertyDescriptor(globalThis, key));
    Object.defineProperty(globalThis, key, { configurable: true, writable: true, value });
  }
  return () => {
    for (const [key, descriptor] of descriptors) {
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    }
  };
}
