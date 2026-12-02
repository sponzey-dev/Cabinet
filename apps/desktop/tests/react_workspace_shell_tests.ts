import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";

import { createWorkspaceShellModel } from "../src/workspace_shell_contract.ts";
import { createWorkspaceShellElement } from "../src/react_workspace_shell.ts";

const shellSource = await readFile(new URL("../src/react_workspace_shell.ts", import.meta.url), "utf8");
import { KO_KR_MESSAGES, type MessageCatalog } from "../src/ko_kr_catalog.ts";

const routes = ["Home", "Search", "Document", "Graph", "Canvas", "Assets", "Backup"] as const;

test("shared shell renders one frame and the contract navigation", () => {
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Search", availableActions: routes, messages: KO_KR_MESSAGES }),
    messages: KO_KR_MESSAGES,
    routeActions: { Home() {}, Graph() {} },
    rootAttributes: { "data-test-state": "Ready" },
    content: React.createElement("section", null, "route content"),
  }));
  assert.equal((markup.match(/class="[^"]*workspace-shell-frame/g) ?? []).length, 1);
  assert.equal((markup.match(/class="desktop-sidebar"/g) ?? []).length, 1);
  assert.equal((markup.match(/class="desktop-topbar"/g) ?? []).length, 1);
  assert.equal((markup.match(/<main/g) ?? []).length, 1);
  for (const label of ["홈", "문서", "지식 지도", "캔버스", "첨부 파일", "백업과 복원"]) assert.match(markup, new RegExp(`>${label}<`));
  assert.doesNotMatch(markup, /data-action="navigate-search"[^>]*aria-current="page"/);
  assert.match(markup, /data-action="navigate-assets"[^>]*disabled/);
  assert.match(markup, /data-test-state="Ready"/);
  for (const icon of ["plus", "search"]) {
    assert.match(markup, new RegExp(`lucide-${icon}`));
  }
  assert.doesNotMatch(markup, /<kbd>|⌘K|⌄|›/);
  assert.match(markup, /data-design-reference="penpot-20260721"/);
  assert.match(markup, /placeholder="문서와 첨부 파일 검색"/);
  assert.doesNotMatch(markup, /penpot-20260713|검색어를 입력하세요|백업 및 복원/);
  assert.doesNotMatch(markup, /tone-(?:teal|blue|amber|rose|slate)/);
  assert.match(markup, /class="nav-marker"/);
});

test("shared shell exposes the global search as an input instead of a navigation button", () => {
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Home", availableActions: routes, messages: KO_KR_MESSAGES }),
    messages: KO_KR_MESSAGES,
    routeActions: {},
    onSearch() {},
    content: React.createElement("section", null, "content"),
  }));
  assert.match(markup, /<form[^>]*class="topbar-search"[^>]*role="search"/);
  assert.match(markup, /<input[^>]*type="search"[^>]*name="workspace-search"/);
  assert.doesNotMatch(markup, /<button[^>]*class="topbar-search"/);
});

test("shared shell search button is explicitly clickable and does not rely on submit-only behavior", () => {
  assert.match(shellSource, /type:\s*"button"[\s\S]{0,220}"data-action":\s*"submit-workspace-search"[\s\S]{0,260}onClick:/);
  assert.match(shellSource, /event\.currentTarget\.form/);
});

test("shared shell routes Escape through an explicit search callback without submitting", () => {
  assert.match(shellSource, /onSearchEscape/);
  assert.match(shellSource, /event\.key !== "Escape"/);
  assert.match(shellSource, /event\.preventDefault\(\)/);
});

test("shared shell opens the global search overlay on search focus through an explicit callback", () => {
  assert.match(shellSource, /onSearchOpen/);
  assert.match(shellSource, /onFocus: \(\) => options\.onSearchOpen\?\.\(\)/);
  assert.doesNotMatch(shellSource, /onFocus: \(\) => options\.onSearch\?\(/);
});

test("shared shell document tree renders every document folder level without exposing file names", () => {
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Document", availableActions: routes, messages: KO_KR_MESSAGES }),
    messages: KO_KR_MESSAGES,
    routeActions: {},
    documentShortcuts: [
      { label: "첫번째 문서", path: "projects/cabinet/first.md", onOpen() {} },
      { label: "두번째 문서", path: "projects/cabinet/second.md" },
      { label: "독서 기록", path: "reading/books/entry.md", onOpen() {} },
    ],
    content: React.createElement("section", null, "editor"),
  }));
  assert.equal((markup.match(/<details/g) ?? []).length, 4);
  assert.match(markup, /<details class="tree-folder" open="" data-document-tree-depth="1">/);
  assert.match(markup, /<details class="tree-folder nested-tree-folder" open="" data-document-tree-depth="2">/);
  assert.match(markup, /<summary class="tree-section-heading nested-tree-heading"/);
  assert.match(markup, /projects<\/summary>/);
  assert.match(markup, /cabinet<\/summary>/);
  assert.match(markup, /reading<\/summary>/);
  assert.match(markup, /books<\/summary>/);
  assert.match(markup, /<button[^>]*class="tree-document-item"[^>]*data-action="open-sidebar-document"[^>]*>첫번째 문서<\/button>/);
  assert.match(markup, /<span[^>]*class="tree-document-item sidebar-current-document"[^>]*aria-current="page"[^>]*>두번째 문서<\/span>/);
  assert.match(markup, /lucide-chevron-down/);
  assert.match(markup, /lucide-chevron-right/);
  assert.doesNotMatch(markup, /first\.md|second\.md|entry\.md/);
});

test("shared shell document tree keeps internal storage paths out of group labels and leaves unassigned documents at root", () => {
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Document", availableActions: routes, messages: KO_KR_MESSAGES }),
    messages: KO_KR_MESSAGES,
    routeActions: {},
    documentShortcuts: [
      { label: "첫번째 문서", path: "notes/doc-4398bd0e-a200-4096-905e-96665da9d655.md", onOpen() {} },
      { label: "두번째 문서", path: "notes/8a730d871507465d8d4fafd540c9d1c2.md", onOpen() {} },
      { label: "그룹 문서", groupLabel: "Milkdown", onOpen() {} },
    ],
    content: React.createElement("section", null, "editor"),
  }));

  assert.match(markup, /Milkdown<\/summary>/);
  assert.match(markup, />첫번째 문서</);
  assert.match(markup, />두번째 문서</);
  assert.doesNotMatch(markup, /미분류<\/summary>/);
  assert.doesNotMatch(markup, />notes<\/summary>|doc-4398bd0e|8a730d871507465d8d4fafd540c9d1c2|\.md/u);
});

test("shared shell exposes group controls and draggable documents without exposing identifiers", () => {
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Document", availableActions: routes, messages: KO_KR_MESSAGES }),
    messages: KO_KR_MESSAGES,
    routeActions: {},
    documentGroups: [{ id: "group-projects", label: "프로젝트" }],
    documentShortcuts: [{ label: "기획 문서", documentKey: "document-secret", groupLabel: "프로젝트", onOpen() {} }],
    onCreateDocumentGroup() {},
    onDeleteDocumentGroup() {},
    onMoveDocumentToGroup() {},
    content: React.createElement("section", null, "editor"),
  }));

  assert.match(markup, /data-action="create-document-group"/);
  assert.match(markup, /data-action="delete-document-group"/);
  assert.match(markup, /data-pointer-draggable="true"/);
  assert.doesNotMatch(markup, /(?:^|\s)draggable="true"/);
  assert.ok(markup.indexOf('class="sidebar-tree-label-row"') < markup.indexOf('class="tree-folder"'));
  assert.match(markup, /sidebar-tree-actions[\s\S]*?<\/div><\/div><details class="tree-folder"/);
  assert.doesNotMatch(markup, /group-projects|document-secret/);
});

test("shared shell nests document folders, exposes child-folder creation, and renders visible hierarchy guides", () => {
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Document", availableActions: routes, messages: KO_KR_MESSAGES }),
    messages: KO_KR_MESSAGES,
    routeActions: {},
    documentGroups: [
      { id: "group-projects", label: "프로젝트" },
      { id: "group-cabinet", label: "Cabinet", parentId: "group-projects" },
    ],
    documentShortcuts: [{
      label: "구조 문서",
      documentKey: "document-secret",
      documentGroupId: "group-cabinet",
      onOpen() {},
    }],
    onCreateDocumentGroup() {},
    onDeleteDocumentGroup() {},
    onMoveDocumentToGroup() {},
    content: React.createElement("section", null, "editor"),
  }));

  assert.match(markup, /data-document-tree-depth="1"[\s\S]*프로젝트[\s\S]*data-document-tree-depth="2"[\s\S]*Cabinet/);
  assert.match(markup, /data-action="create-child-document-group"/);
  assert.match(markup, /class="tree-folder-children"/);
  assert.match(markup, /Cabinet[\s\S]*구조 문서/);
  assert.doesNotMatch(markup, /group-projects|group-cabinet|document-secret/);
});

test("shared shell completes pointer drops directly on folder and root targets", () => {
  assert.match(shellSource, /finishPointerDrop/);
  assert.match(shellSource, /onPointerUp: canAcceptDocumentDrop/);
  assert.match(shellSource, /onPointerUp: onMoveDocument/);
});

test("shared shell uses app-owned group dialogs instead of webview prompt dialogs", async () => {
  const source = await readFile(new URL("../src/react_workspace_shell.ts", import.meta.url), "utf8");
  assert.match(source, /function DocumentTreeGroupControls/);
  assert.match(source, /document-tree-group-dialog/);
  assert.match(source, /confirm-create-document-group/);
  assert.match(source, /confirm-delete-document-group/);
  assert.doesNotMatch(source, /globalThis\.(?:prompt|confirm)/);
});

test("shared shell document tree marks the active document without removing its open action", () => {
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Document", availableActions: routes, messages: KO_KR_MESSAGES }),
    messages: KO_KR_MESSAGES,
    routeActions: {},
    documentShortcuts: [
      { label: "현재 문서", path: "projects/current.md", active: true, onOpen() {} },
    ],
    content: React.createElement("section", null, "editor"),
  }));

  assert.match(markup, /<button[^>]*class="tree-document-item sidebar-current-document"[^>]*data-action="open-sidebar-document"[^>]*aria-current="page"[^>]*>현재 문서<\/button>/);
});

test("shared shell renders a custom presentation topbar without domain knowledge", () => {
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Document", availableActions: routes, messages: KO_KR_MESSAGES }),
    messages: KO_KR_MESSAGES,
    routeActions: {},
    topbarContent: React.createElement("button", { "data-action": "save-document" }, "저장"),
    content: React.createElement("section", null, "editor"),
  }));
  assert.equal((markup.match(/<header/g) ?? []).length, 1);
  assert.match(markup, /data-action="save-document"/);
  assert.doesNotMatch(markup, /data-action="toggle-theme"/);
});

test("shared shell owns one persistent global status host", () => {
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Document", availableActions: routes, messages: KO_KR_MESSAGES }),
    messages: KO_KR_MESSAGES,
    routeActions: {},
    globalLayer: React.createElement("div", { role: "alert" }, "저장 필요"),
    content: React.createElement("section", null, "editor"),
  }));
  assert.equal((markup.match(/data-workspace-global-host/g) ?? []).length, 1);
  assert.match(markup, /data-workspace-global-host[^>]*><div role="alert">저장 필요/);
});

test("shared shell renders visible and accessible chrome through the injected catalog", () => {
  const messages: MessageCatalog = Object.freeze({ message: (key) => `fixture:${key}` });
  const markup = renderToStaticMarkup(createWorkspaceShellElement({
    model: createWorkspaceShellModel({ route: "Home", availableActions: routes, messages }),
    messages,
    routeActions: {},
    content: React.createElement("section", null, "content"),
  }));
  for (const key of ["shell.brand", "shell.local", "shell.newDocument", "shell.cabinet", "shell.saved", "shell.navigationLabel", "shell.documentTreeLabel"]) {
    assert.match(markup, new RegExp(`fixture:${key}`));
  }
  assert.doesNotMatch(markup, /data-action="(?:open-settings|toggle-theme|open-ai)"/);
  assert.doesNotMatch(markup, />Light</);
});

test("shared shell uses the fixed icon dependency and one route-neutral navigation marker", async () => {
  const [source, manifest] = await Promise.all([
    readFile(new URL("../src/react_workspace_shell.ts", import.meta.url), "utf8"),
    readFile(new URL("../package.json", import.meta.url), "utf8"),
  ]);
  assert.match(source, /from "lucide-react"/);
  for (const icon of ["Plus", "Search", "ChevronDown", "ChevronRight"]) {
    assert.match(source, new RegExp(`\\b${icon}\\b`));
  }
  assert.doesNotMatch(source, /const tones|tone-\$\{/);
  assert.equal(typeof JSON.parse(manifest).dependencies["lucide-react"], "string");
});
