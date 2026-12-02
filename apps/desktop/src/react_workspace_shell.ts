import React from "react";
import { createPortal } from "react-dom";
import { ChevronDown, ChevronRight, FolderPlus, Plus, Search, Trash2 } from "lucide-react";

import type { WorkspaceShellModel, WorkspaceShellRouteKind } from "./workspace_shell_contract.ts";
import type { MessageCatalog } from "./ko_kr_catalog.ts";
import {
  createIdleDocumentTreeDragState,
  transitionDocumentTreeDrag,
  type DocumentTreeDragState,
} from "./document_tree_drag_state.ts";

export interface WorkspaceShellDocumentShortcut {
  readonly label: string;
  readonly documentKey?: string;
  readonly path?: string;
  readonly groupLabel?: string;
  readonly documentGroupId?: string;
  readonly parentLabel?: string;
  readonly active?: boolean;
  readonly actionId?: string;
  readonly onOpen?: () => void;
}

export interface WorkspaceShellDocumentGroup {
  readonly id: string;
  readonly label: string;
  readonly parentId?: string;
}

export interface WorkspaceShellDocumentTreeOptions {
  readonly documentShortcuts?: readonly WorkspaceShellDocumentShortcut[];
  readonly documentGroups?: readonly WorkspaceShellDocumentGroup[];
  readonly onCreateDocumentGroup?: (label: string, parentGroupId?: string) => void;
  readonly onDeleteDocumentGroup?: (groupId: string) => void;
  readonly onMoveDocumentToGroup?: (documentKey: string, groupId: string | undefined) => void;
  readonly sidebarAfterDocumentTree?: React.ReactNode;
}

export interface WorkspaceShellElementOptions extends WorkspaceShellDocumentTreeOptions {
  readonly model: WorkspaceShellModel;
  readonly messages: MessageCatalog;
  readonly routeActions: Readonly<Partial<Record<WorkspaceShellRouteKind, () => void>>>;
  readonly rootAttributes?: Readonly<Record<string, string>>;
  readonly rootClassName?: string;
  readonly onCreateDocument?: () => void;
  readonly onSearchOpen?: () => void;
  readonly onSearch?: (query?: string) => void;
  readonly onSearchEscape?: (query: string) => void;
  readonly searchValue?: string;
  readonly searchAriaLabel?: string;
  readonly searchActionId?: string;
  readonly savedStatus?: string;
  readonly mainClassName?: string;
  readonly topbarContent?: React.ReactNode;
  readonly topbarClassName?: string;
  readonly globalLayer?: React.ReactNode;
  readonly content: React.ReactNode;
}

const SHELL_ICON_PROPS = Object.freeze({ size: 15, strokeWidth: 2, "aria-hidden": true });

export function createWorkspaceShellElement(options: WorkspaceShellElementOptions): React.ReactElement {
  const e = React.createElement;
  const message = options.messages.message;
  const submitSearch = (query: FormDataEntryValue | null): void => {
    if (!options.onSearch) return;
    options.onSearch(typeof query === "string" ? query.trim() : "");
  };
  const outlet = React.isValidElement(options.content) && options.content.type === "main"
    ? React.cloneElement(options.content as React.ReactElement<{ className?: string }>, {
        className: options.mainClassName ?? (options.content.props as { className?: string }).className ?? "desktop-main",
        tabIndex: -1,
        "data-workspace-route-main": "true",
      })
    : e("main", { className: options.mainClassName ?? "desktop-main", tabIndex: -1, "data-workspace-route-main": "true" }, options.content);
  return e(
    "div",
    {
      className: `desktop-shell cabinet-home-shell workspace-shell-frame${options.rootClassName ? ` ${options.rootClassName}` : ""}`,
      "data-cabinet-react-root": "mounted",
      "data-design-reference": "penpot-20260721",
      "data-shell-route": options.model.route,
      "data-shell-variant": options.model.variant,
      ...options.rootAttributes,
    },
    e(
      "aside",
      { className: "desktop-sidebar" },
      e("div", { className: "sidebar-brand-row" }, e("strong", { className: "desktop-wordmark" }, message("shell.brand")), e("span", { className: "local-badge" }, message("shell.local"))),
      e("button", { type: "button", className: "sidebar-new-document", "data-action": "new-document", onClick: options.onCreateDocument, disabled: !options.onCreateDocument }, e(Plus, SHELL_ICON_PROPS), message("shell.newDocument")),
      e("section", { className: "cabinet-summary", "aria-label": message("shell.cabinet") }, e("span", { className: "cabinet-summary-mark", "aria-hidden": "true" }), e("div", null, e("strong", null, message("shell.cabinet")), e("small", null, message("shell.cabinetStorage")))),
      e("nav", { className: "primary-navigation", "aria-label": message("shell.navigationLabel") }, options.model.navigation.map((item) => {
        const action = options.routeActions[item.route];
        return e("button", {
          key: item.route,
          type: "button",
          className: item.active ? "nav-item active" : "nav-item",
          "data-action": `navigate-${item.route.toLowerCase()}`,
          "aria-current": item.active ? "page" : undefined,
          disabled: item.active || !action,
          onClick: action,
        }, e("span", { className: "nav-marker", "aria-hidden": "true" }), item.label);
      })),
      e(DocumentTreeSection, {
        label: message("shell.documentTreeLabel"),
        shortcuts: options.documentShortcuts ?? [],
        groups: options.documentGroups ?? [],
        onCreateGroup: options.onCreateDocumentGroup,
        onDeleteGroup: options.onDeleteDocumentGroup,
        onMoveDocument: options.onMoveDocumentToGroup,
      }),
      options.sidebarAfterDocumentTree,
      e("div", { className: "sidebar-footer" }, e("span", { className: "saved-indicator" }, e("i", { "aria-hidden": "true" }), options.savedStatus ?? message("shell.saved"))),
    ),
    e("header", { className: `desktop-topbar${options.topbarClassName ? ` ${options.topbarClassName}` : ""}` }, options.topbarContent ?? e(
      "form",
      {
        className: "topbar-search",
        role: "search",
        onSubmit: (event: React.FormEvent<HTMLFormElement>) => {
          event.preventDefault();
          submitSearch(new FormData(event.currentTarget).get("workspace-search"));
        },
      },
      e("button", {
        type: "button",
        className: "topbar-search-submit",
        "data-action": "submit-workspace-search",
        disabled: !options.onSearch,
        "aria-label": message("shell.searchPrompt"),
        onClick: (event: React.MouseEvent<HTMLButtonElement>) => {
          submitSearch(new FormData(event.currentTarget.form ?? undefined).get("workspace-search"));
        },
      }, e(Search, SHELL_ICON_PROPS)),
      e("input", {
        key: options.searchValue ?? "",
        type: "search",
        name: "workspace-search",
        defaultValue: options.searchValue ?? "",
        "data-action": options.searchActionId ?? "workspace-search-input",
        placeholder: message("shell.searchPlaceholder"),
        disabled: !options.onSearch,
        "aria-label": options.searchAriaLabel ?? message("shell.searchPrompt"),
        onFocus: () => options.onSearchOpen?.(),
        onKeyDown: (event: React.KeyboardEvent<HTMLInputElement>) => {
          if (event.key !== "Escape" || !options.onSearchEscape) return;
          event.preventDefault();
          event.stopPropagation();
          const query = event.currentTarget.value.trim();
          if (query) event.currentTarget.value = "";
          options.onSearchEscape(query);
        },
      }),
    )),
    outlet,
    e("div", { className: "workspace-global-host", "data-workspace-global-host": "mounted" }, options.globalLayer),
  );
}

interface DocumentTreeSectionProps {
  readonly label: string;
  readonly shortcuts: readonly WorkspaceShellDocumentShortcut[];
  readonly groups: readonly WorkspaceShellDocumentGroup[];
  readonly onCreateGroup?: (label: string, parentGroupId?: string) => void;
  readonly onDeleteGroup?: (groupId: string) => void;
  readonly onMoveDocument?: (documentKey: string, groupId: string | undefined) => void;
}

interface PointerDragOrigin {
  readonly documentKey: string;
  readonly label: string;
  readonly x: number;
  readonly y: number;
}

interface PointerDragPreview {
  readonly label: string;
  readonly x: number;
  readonly y: number;
}

interface PointerDropCoordinates {
  readonly clientX: number;
  readonly clientY: number;
}

function DocumentTreeSection({
  label,
  shortcuts = [],
  groups = [],
  onCreateGroup,
  onDeleteGroup,
  onMoveDocument,
}: DocumentTreeSectionProps): React.ReactElement {
  const e = React.createElement;
  const documentShortcuts = Array.isArray(shortcuts) ? shortcuts : [];
  const documentGroups = Array.isArray(groups) ? groups : [];
  const [dragState, setDragState] = React.useState<DocumentTreeDragState>(createIdleDocumentTreeDragState);
  const [dragPreview, setDragPreview] = React.useState<PointerDragPreview | undefined>(undefined);
  const dragStateRef = React.useRef<DocumentTreeDragState>(createIdleDocumentTreeDragState());
  const pointerOrigin = React.useRef<PointerDragOrigin | undefined>(undefined);
  const pointerMoved = React.useRef(false);
  const suppressedClickDocument = React.useRef<string | undefined>(undefined);

  const updateDragState = React.useCallback((nextState: DocumentTreeDragState) => {
    dragStateRef.current = nextState;
    setDragState(nextState);
  }, []);

  const cancelPointerDrag = React.useCallback(() => {
    pointerOrigin.current = undefined;
    pointerMoved.current = false;
    setDragPreview(undefined);
    updateDragState(transitionDocumentTreeDrag(dragStateRef.current, { type: "Cancel" }).state);
  }, [updateDragState]);

  const finishPointerDrop = React.useCallback((groupId: string | undefined, coordinates?: PointerDropCoordinates): boolean => {
    const origin = pointerOrigin.current;
    if (origin && coordinates && Math.hypot(coordinates.clientX - origin.x, coordinates.clientY - origin.y) >= 6) {
      pointerMoved.current = true;
    }
    if (!origin || !pointerMoved.current) {
      cancelPointerDrag();
      return false;
    }
    suppressedClickDocument.current = origin.documentKey;
    globalThis.setTimeout(() => {
      if (suppressedClickDocument.current === origin.documentKey) suppressedClickDocument.current = undefined;
    }, 0);
    const transition = transitionDocumentTreeDrag(
      dragStateRef.current,
      groupId ? { type: "DropOnGroup", groupId } : { type: "DropOnRoot" },
    );
    pointerOrigin.current = undefined;
    pointerMoved.current = false;
    setDragPreview(undefined);
    updateDragState(transition.state);
    if (transition.move) onMoveDocument?.(transition.move.documentKey, transition.move.groupId);
    return Boolean(transition.move);
  }, [cancelPointerDrag, onMoveDocument, updateDragState]);

  React.useEffect(() => {
    if (dragState.status !== "Dragging") return undefined;
    const handlePointerMove = (event: PointerEvent): void => {
      const origin = pointerOrigin.current;
      if (!origin) return;
      if (Math.hypot(event.clientX - origin.x, event.clientY - origin.y) >= 6) {
        pointerMoved.current = true;
        setDragPreview({ label: origin.label, x: event.clientX, y: event.clientY });
      }
    };
    const handlePointerUp = (event: PointerEvent): void => {
      if (!pointerOrigin.current || !pointerMoved.current) {
        cancelPointerDrag();
        return;
      }
      const target = globalThis.document?.elementFromPoint(event.clientX, event.clientY);
      const groupLabel = target?.closest<HTMLElement>("[data-document-tree-drop-group]")?.dataset.documentTreeDropGroup;
      const group = documentGroups.find((candidate) => candidate.label === groupLabel);
      if (group) {
        finishPointerDrop(group.id, event);
      } else if (target?.closest(".sidebar-document-tree")) {
        finishPointerDrop(undefined, event);
      } else {
        cancelPointerDrag();
      }
    };
    globalThis.addEventListener("pointermove", handlePointerMove);
    globalThis.addEventListener("pointerup", handlePointerUp);
    globalThis.addEventListener("pointercancel", cancelPointerDrag);
    return () => {
      globalThis.removeEventListener("pointermove", handlePointerMove);
      globalThis.removeEventListener("pointerup", handlePointerUp);
      globalThis.removeEventListener("pointercancel", cancelPointerDrag);
    };
  }, [cancelPointerDrag, documentGroups, dragState.status, finishPointerDrop]);

  const beginPointerDrag = (documentKey: string, label: string, event: React.PointerEvent<HTMLElement>): void => {
    if (event.button !== 0 || !onMoveDocument) return;
    pointerOrigin.current = { documentKey, label, x: event.clientX, y: event.clientY };
    pointerMoved.current = false;
    setDragPreview(undefined);
    updateDragState(transitionDocumentTreeDrag(dragStateRef.current, { type: "Start", documentKey }).state);
  };
  const consumeSuppressedClick = (documentKey: string): boolean => {
    if (suppressedClickDocument.current !== documentKey) return false;
    suppressedClickDocument.current = undefined;
    return true;
  };

  return e(
    "section",
    {
      className: "sidebar-document-tree",
      "aria-label": label,
      "data-document-dragging": dragState.status === "Dragging" ? "true" : "false",
      onPointerUp: onMoveDocument ? (event: React.PointerEvent<HTMLElement>) => {
        if (dragStateRef.current.status !== "Dragging") return;
        const target = event.target as Element;
        if (target.closest("[data-document-tree-drop-group]")) return;
        if (!finishPointerDrop(undefined, event)) return;
        event.preventDefault();
        event.stopPropagation();
      } : undefined,
    },
    e(
      "div",
      {
        className: "sidebar-tree-label-row",
      },
      e("p", { className: "sidebar-section-label" }, label),
      e(DocumentTreeGroupControls, {
        groups: documentGroups,
        onCreate: onCreateGroup,
        onDelete: onDeleteGroup,
      }),
    ),
    ...renderDocumentShortcutTree(e, documentShortcuts, documentGroups, {
      dragState,
      groups: documentGroups,
      onCreateDocumentGroup: onCreateGroup,
      onDeleteDocumentGroup: onDeleteGroup,
      onMoveDocumentToGroup: onMoveDocument,
      onPointerDragStart: beginPointerDrag,
      onPointerDropGroup: finishPointerDrop,
      consumeSuppressedClick,
    }),
    dragPreview && globalThis.document?.body
      ? createPortal(e("div", {
          className: "document-tree-drag-preview",
          "aria-hidden": "true",
          style: { left: dragPreview.x, top: dragPreview.y },
        }, dragPreview.label), globalThis.document.body)
      : null,
  );
}

interface DocumentTreeGroupControlsProps {
  readonly groups: readonly WorkspaceShellDocumentGroup[];
  readonly onCreate?: (label: string, parentGroupId?: string) => void;
  readonly onDelete?: (groupId: string) => void;
}

function DocumentTreeGroupControls({ groups, onCreate, onDelete }: DocumentTreeGroupControlsProps): React.ReactElement {
  const e = React.createElement;
  const [dialog, setDialog] = React.useState<"Create" | "Delete" | undefined>(undefined);
  const [draftLabel, setDraftLabel] = React.useState("");
  const [selectedGroupId, setSelectedGroupId] = React.useState("");
  const [error, setError] = React.useState("");
  const close = (): void => {
    setDialog(undefined);
    setDraftLabel("");
    setError("");
  };
  const openCreate = (): void => {
    setDraftLabel("");
    setError("");
    setDialog("Create");
  };
  const openDelete = (): void => {
    if (!groups.length) return;
    setSelectedGroupId(groups[0]?.id ?? "");
    setError("");
    setDialog("Delete");
  };
  const submitCreate = (event: React.FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    const label = draftLabel.trim();
    if (!label) {
      setError("폴더 이름을 입력하세요.");
      return;
    }
    if (groups.some((group) => !group.parentId && group.label === label)) {
      setError("같은 이름의 폴더가 이미 있습니다.");
      return;
    }
    onCreate?.(label, undefined);
    close();
  };
  const submitDelete = (event: React.FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    const group = groups.find((candidate) => candidate.id === selectedGroupId);
    if (!group) {
      setError("삭제할 폴더를 선택하세요.");
      return;
    }
    onDelete?.(group.id);
    close();
  };
  return e(React.Fragment, null,
    e("div", { className: "sidebar-tree-actions", "aria-label": "문서 그룹 관리" },
      onCreate ? e("button", {
        type: "button", className: "sidebar-tree-add-group", "data-action": "create-document-group", "aria-label": "새 프로젝트 폴더", title: "새 프로젝트 폴더", onClick: openCreate,
      }, e(FolderPlus, SHELL_ICON_PROPS)) : null,
      onDelete ? e("button", {
        type: "button", className: "sidebar-tree-delete-group", "data-action": "delete-document-group", "aria-label": "프로젝트 폴더 삭제", title: groups.length ? "프로젝트 폴더 삭제" : "삭제할 프로젝트 폴더가 없습니다.", disabled: !groups.length, onClick: openDelete,
      }, e(Trash2, SHELL_ICON_PROPS)) : null,
    ),
    dialog === "Create" ? e("div", { className: "document-tree-group-dialog-backdrop", role: "presentation" },
      e("form", { className: "document-tree-group-dialog", role: "dialog", "aria-modal": true, "aria-labelledby": "document-group-create-title", onSubmit: submitCreate },
        e("h2", { id: "document-group-create-title" }, "프로젝트 폴더 만들기"),
        e("label", { htmlFor: "document-group-name" }, "폴더 이름"),
        e("input", { id: "document-group-name", value: draftLabel, maxLength: 64, autoFocus: true, onChange: (event: React.ChangeEvent<HTMLInputElement>) => setDraftLabel(event.currentTarget.value) }),
        error ? e("p", { className: "document-tree-group-dialog-error", role: "alert" }, error) : null,
        e("div", { className: "document-tree-group-dialog-actions" },
          e("button", { type: "button", onClick: close }, "취소"),
          e("button", { type: "submit", className: "primary-action", "data-action": "confirm-create-document-group" }, "만들기"),
        ),
      ),
    ) : null,
    dialog === "Delete" ? e("div", { className: "document-tree-group-dialog-backdrop", role: "presentation" },
      e("form", { className: "document-tree-group-dialog", role: "dialog", "aria-modal": true, "aria-labelledby": "document-group-delete-title", onSubmit: submitDelete },
        e("h2", { id: "document-group-delete-title" }, "프로젝트 폴더 삭제"),
        e("p", null, "폴더를 삭제해도 문서는 루트에 유지됩니다."),
        e("label", { htmlFor: "document-group-delete-select" }, "삭제할 폴더"),
        e("select", { id: "document-group-delete-select", value: selectedGroupId, onChange: (event: React.ChangeEvent<HTMLSelectElement>) => setSelectedGroupId(event.currentTarget.value) }, groups.map((group) => e("option", { key: group.id, value: group.id }, group.label))),
        error ? e("p", { className: "document-tree-group-dialog-error", role: "alert" }, error) : null,
        e("div", { className: "document-tree-group-dialog-actions" },
          e("button", { type: "button", onClick: close }, "취소"),
          e("button", { type: "submit", className: "danger-action", "data-action": "confirm-delete-document-group" }, "삭제"),
        ),
      ),
    ) : null,
  );
}

interface DocumentShortcutTreeNode {
  readonly label: string;
  readonly groupId?: string;
  readonly children: readonly DocumentShortcutTreeNode[];
  readonly shortcuts: readonly WorkspaceShellDocumentShortcut[];
}

function renderDocumentShortcutTree(
  e: typeof React.createElement,
  shortcuts: readonly WorkspaceShellDocumentShortcut[],
  groups: readonly WorkspaceShellDocumentGroup[],
  interactions: DocumentShortcutTreeInteractions,
): readonly React.ReactNode[] {
  const root = createDocumentShortcutTree(shortcuts, groups);
  return renderDocumentShortcutChildren(e, root, "root", 0, interactions);
}

interface DocumentShortcutTreeInteractions {
  readonly dragState: DocumentTreeDragState;
  readonly groups: readonly WorkspaceShellDocumentGroup[];
  readonly onCreateDocumentGroup?: (label: string, parentGroupId?: string) => void;
  readonly onDeleteDocumentGroup?: (groupId: string) => void;
  readonly onMoveDocumentToGroup?: (documentKey: string, groupId: string | undefined) => void;
  readonly onPointerDragStart: (documentKey: string, label: string, event: React.PointerEvent<HTMLElement>) => void;
  readonly onPointerDropGroup: (groupId: string, coordinates: PointerDropCoordinates) => boolean;
  readonly consumeSuppressedClick: (documentKey: string) => boolean;
}

function renderDocumentShortcutChildren(
  e: typeof React.createElement,
  node: DocumentShortcutTreeNode,
  keyPrefix: string,
  depth: number,
  interactions: DocumentShortcutTreeInteractions,
): readonly React.ReactNode[] {
  return [
    ...node.children.map((child, index) => renderDocumentShortcutFolder(e, child, `${keyPrefix}-folder-${index}`, depth + 1, interactions)),
    ...node.shortcuts.map((shortcut, index) => renderDocumentShortcutItem(e, shortcut, `${keyPrefix}-doc-${index}`, depth, interactions)),
  ];
}

function renderDocumentShortcutFolder(
  e: typeof React.createElement,
  node: DocumentShortcutTreeNode,
  key: string,
  depth: number,
  interactions: DocumentShortcutTreeInteractions,
): React.ReactNode {
  const canAcceptDocumentDrop = Boolean(node.groupId && interactions.onMoveDocumentToGroup);
  return e(
    "details",
    {
      key,
      className: `${depth > 1 ? "tree-folder nested-tree-folder" : "tree-folder"}${interactions.dragState.status === "Dragging" ? " pointer-drop-ready" : ""}`,
      open: true,
      "data-document-tree-depth": depth,
      "data-document-tree-drop-group": node.groupId ? node.label : undefined,
      onPointerUp: canAcceptDocumentDrop ? (event: React.PointerEvent<HTMLElement>) => {
        if (interactions.dragState.status !== "Dragging") return;
        if (!interactions.onPointerDropGroup(node.groupId ?? "", event)) return;
        event.preventDefault();
        event.stopPropagation();
      } : undefined,
    },
    e(
      "summary",
      {
        className: "tree-section-heading nested-tree-heading",
      },
      e(ChevronRight, { ...SHELL_ICON_PROPS, className: "tree-closed-icon" }),
      e(ChevronDown, { ...SHELL_ICON_PROPS, className: "tree-open-icon" }),
      node.label,
    ),
    node.groupId ? e("div", { className: "tree-folder-actions" },
      interactions.onCreateDocumentGroup ? e(DocumentTreeChildGroupControl, {
        groups: interactions.groups,
        parentGroupId: node.groupId,
        parentLabel: node.label,
        onCreate: interactions.onCreateDocumentGroup,
      }) : null,
      interactions.onDeleteDocumentGroup ? e("button", {
        type: "button", className: "tree-folder-delete", "data-action": "delete-document-group", "aria-label": `${node.label} 그룹 삭제`, title: "그룹 삭제", onClick: (event: React.MouseEvent<HTMLButtonElement>) => {
          event.preventDefault();
          event.stopPropagation();
          interactions.onDeleteDocumentGroup?.(node.groupId);
        },
      }, e(Trash2, SHELL_ICON_PROPS)) : null,
    ) : null,
    e("div", { className: "tree-folder-children" }, ...renderDocumentShortcutChildren(e, node, key, depth, interactions)),
  );
}

interface DocumentTreeChildGroupControlProps {
  readonly groups: readonly WorkspaceShellDocumentGroup[];
  readonly parentGroupId: string;
  readonly parentLabel: string;
  readonly onCreate: (label: string, parentGroupId?: string) => void;
}

function DocumentTreeChildGroupControl({
  groups,
  parentGroupId,
  parentLabel,
  onCreate,
}: DocumentTreeChildGroupControlProps): React.ReactElement {
  const e = React.createElement;
  const titleId = React.useId();
  const inputId = React.useId();
  const [open, setOpen] = React.useState(false);
  const [draftLabel, setDraftLabel] = React.useState("");
  const [error, setError] = React.useState("");
  const close = (): void => {
    setOpen(false);
    setDraftLabel("");
    setError("");
  };
  const submit = (event: React.FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    const label = draftLabel.trim();
    if (!label) {
      setError("폴더 이름을 입력하세요.");
      return;
    }
    if (groups.some((group) => group.parentId === parentGroupId && group.label === label)) {
      setError("같은 위치에 같은 이름의 폴더가 이미 있습니다.");
      return;
    }
    onCreate(label, parentGroupId);
    close();
  };
  return e(React.Fragment, null,
    e("button", {
      type: "button",
      className: "tree-folder-add",
      "data-action": "create-child-document-group",
      "aria-label": `${parentLabel} 안에 폴더 추가`,
      title: "하위 폴더 추가",
      onClick: (event: React.MouseEvent<HTMLButtonElement>) => {
        event.preventDefault();
        event.stopPropagation();
        setOpen(true);
      },
    }, e(FolderPlus, SHELL_ICON_PROPS)),
    open ? e("div", { className: "document-tree-group-dialog-backdrop", role: "presentation" },
      e("form", {
        className: "document-tree-group-dialog",
        role: "dialog",
        "aria-modal": true,
        "aria-labelledby": titleId,
        onSubmit: submit,
      },
      e("h2", { id: titleId }, "하위 폴더 만들기"),
      e("p", null, `${parentLabel} 폴더 안에 생성합니다.`),
      e("label", { htmlFor: inputId }, "폴더 이름"),
      e("input", {
        id: inputId,
        value: draftLabel,
        maxLength: 64,
        autoFocus: true,
        onChange: (event: React.ChangeEvent<HTMLInputElement>) => setDraftLabel(event.currentTarget.value),
      }),
      error ? e("p", { className: "document-tree-group-dialog-error", role: "alert" }, error) : null,
      e("div", { className: "document-tree-group-dialog-actions" },
        e("button", { type: "button", onClick: close }, "취소"),
        e("button", { type: "submit", className: "primary-action", "data-action": "confirm-create-child-document-group" }, "만들기"),
      ))) : null,
  );
}

function renderDocumentShortcutItem(
  e: typeof React.createElement,
  shortcut: WorkspaceShellDocumentShortcut,
  key: string,
  depth: number,
  interactions: DocumentShortcutTreeInteractions,
): React.ReactNode {
  const className = shortcut.active || !shortcut.onOpen ? "tree-document-item sidebar-current-document" : "tree-document-item";
  const style = { "--tree-depth": Math.max(1, depth + 1) } as React.CSSProperties;
  return shortcut.onOpen
    ? e("button", {
      key, type: "button", className, style, "data-action": shortcut.actionId ?? "open-sidebar-document", "aria-current": shortcut.active ? "page" : undefined,
      "data-pointer-draggable": Boolean(shortcut.documentKey && interactions.onMoveDocumentToGroup) ? "true" : undefined,
      "aria-grabbed": shortcut.documentKey && interactions.dragState.status === "Dragging" && interactions.dragState.documentKey === shortcut.documentKey ? true : undefined,
      onPointerDown: shortcut.documentKey && interactions.onMoveDocumentToGroup ? (event: React.PointerEvent<HTMLButtonElement>) => {
        interactions.onPointerDragStart(shortcut.documentKey ?? "", shortcut.label, event);
      } : undefined,
      onClick: (event: React.MouseEvent<HTMLButtonElement>) => {
        if (shortcut.documentKey && interactions.consumeSuppressedClick(shortcut.documentKey)) {
          event.preventDefault();
          event.stopPropagation();
          return;
        }
        shortcut.onOpen?.();
      },
    }, shortcut.label)
    : e("span", { key, className, style, "aria-current": "page" }, shortcut.label);
}

function createDocumentShortcutTree(
  shortcuts: readonly WorkspaceShellDocumentShortcut[],
  groups: readonly WorkspaceShellDocumentGroup[],
): DocumentShortcutTreeNode {
  const root = mutableTreeNode("");
  const groupById = new Map(groups.map((group) => [group.id, group]));
  const groupNodes = new Map<string, MutableDocumentShortcutTreeNode>();
  const appendGroup = (group: WorkspaceShellDocumentGroup, visiting = new Set<string>()): MutableDocumentShortcutTreeNode => {
    const existing = groupNodes.get(group.id);
    if (existing) return existing;
    if (visiting.has(group.id)) return root;
    const nextVisiting = new Set(visiting).add(group.id);
    const parent = group.parentId && groupById.has(group.parentId)
      ? appendGroup(groupById.get(group.parentId)!, nextVisiting)
      : root;
    const node = childTreeNode(parent, group.label, group.id);
    groupNodes.set(group.id, node);
    return node;
  };
  for (const group of groups) appendGroup(group);
  for (const shortcut of shortcuts) {
    let cursor = shortcut.documentGroupId ? groupNodes.get(shortcut.documentGroupId) ?? root : root;
    if (cursor === root) {
      for (const segment of documentTreeSegments(shortcut)) {
        cursor = childTreeNode(cursor, segment);
      }
    }
    cursor.shortcuts.push(shortcut);
  }
  return freezeTreeNode(root);
}

interface MutableDocumentShortcutTreeNode {
  readonly label: string;
  groupId?: string;
  readonly children: Map<string, MutableDocumentShortcutTreeNode>;
  readonly shortcuts: WorkspaceShellDocumentShortcut[];
}

function mutableTreeNode(label: string): MutableDocumentShortcutTreeNode {
  return { label, children: new Map(), shortcuts: [] };
}

function childTreeNode(
  parent: MutableDocumentShortcutTreeNode,
  label: string,
  groupId?: string,
): MutableDocumentShortcutTreeNode {
  const existing = parent.children.get(label);
  if (existing) {
    if (groupId) existing.groupId = groupId;
    return existing;
  }
  const child = mutableTreeNode(label);
  child.groupId = groupId;
  parent.children.set(label, child);
  return child;
}

function freezeTreeNode(node: MutableDocumentShortcutTreeNode): DocumentShortcutTreeNode {
  return Object.freeze({
    label: node.label,
    groupId: node.groupId,
    children: Object.freeze([...node.children.values()].map(freezeTreeNode)),
    shortcuts: Object.freeze([...node.shortcuts]),
  });
}

function documentTreeSegments(shortcut: WorkspaceShellDocumentShortcut): readonly string[] {
  const explicit = [shortcut.groupLabel, shortcut.parentLabel]
    .map((segment) => segment?.trim())
    .filter((segment): segment is string => Boolean(segment));
  if (explicit.length > 0) return explicit;
  const path = shortcut.path?.replace(/\\/gu, "/");
  if (!path) return [];
  const segments = path.split("/").map((segment) => stripMarkdownExtension(segment.trim())).filter(Boolean);
  const folders = segments.length > 1 ? segments.slice(0, -1) : [];
  const visibleFolders = folders.filter(isUserFacingDocumentGroupSegment);
  return visibleFolders;
}


function stripMarkdownExtension(value: string): string {
  return value.replace(/\.md$/iu, "");
}

function isUserFacingDocumentGroupSegment(value: string): boolean {
  if (value === "notes" || value === "documents" || value === "doc") return false;
  if (/^doc-[a-f0-9-]{8,}$/iu.test(value)) return false;
  if (/^[a-f0-9]{32,}$/iu.test(value)) return false;
  if (/^[a-f0-9]{8}-[a-f0-9-]{27,}$/iu.test(value)) return false;
  return true;
}
