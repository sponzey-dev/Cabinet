import React from "react";

import { KO_KR_MESSAGES } from "./ko_kr_catalog.ts";
import type { LocalRestSettingsState } from "./local_rest_settings_controller.ts";
import { ReactLocalRestSettingsPanel } from "./react_local_rest_settings_panel.ts";
import {
  createWorkspaceShellElement,
  type WorkspaceShellDocumentTreeOptions,
} from "./react_workspace_shell.ts";
import {
  createWorkspaceShellModel,
  WORKSPACE_SHELL_PRIMARY_ROUTES,
  type WorkspaceShellRouteKind,
} from "./workspace_shell_contract.ts";

export interface DesktopLocalRestSettingsElementOptions extends WorkspaceShellDocumentTreeOptions {
  readonly state: LocalRestSettingsState;
  readonly routeActions: Readonly<Partial<Record<WorkspaceShellRouteKind, () => void>>>;
  readonly onEnable: () => void;
  readonly onRotate: () => void;
  readonly onDisable: () => void;
  readonly onClearToken: () => void;
  readonly onCopyEndpoint: () => void;
  readonly onCopyToken: () => void;
}

/** Route entry control for the narrowly-scoped personal local REST settings surface. */
export function ReactLocalRestSettingsNavigation({ onOpen }: Readonly<{ onOpen: () => void }>): React.ReactElement {
  return React.createElement("button", {
    type: "button",
    className: "sidebar-local-rest-settings",
    "data-action": "open-settings",
    onClick: onOpen,
  }, "로컬 REST 연결");
}

/** Common workspace shell composed with the narrowly-scoped personal local REST settings surface. */
export function createDesktopLocalRestSettingsElement(
  options: DesktopLocalRestSettingsElementOptions,
): React.ReactElement {
  const e = React.createElement;
  return createWorkspaceShellElement({
    model: createWorkspaceShellModel({
      route: "Settings",
      availableActions: WORKSPACE_SHELL_PRIMARY_ROUTES,
      messages: KO_KR_MESSAGES,
    }),
    messages: KO_KR_MESSAGES,
    routeActions: options.routeActions,
    onSearch: options.routeActions.Search,
    onCreateDocument: options.routeActions.Document,
    documentShortcuts: options.documentShortcuts,
    documentGroups: options.documentGroups,
    onCreateDocumentGroup: options.onCreateDocumentGroup,
    onDeleteDocumentGroup: options.onDeleteDocumentGroup,
    onMoveDocumentToGroup: options.onMoveDocumentToGroup,
    sidebarAfterDocumentTree: options.sidebarAfterDocumentTree,
    rootClassName: "local-rest-settings-shell",
    content: e("section", { className: "local-rest-settings-main" },
      e(ReactLocalRestSettingsPanel, {
        state: options.state,
        onEnable: options.onEnable,
        onRotate: options.onRotate,
        onDisable: options.onDisable,
        onClearToken: options.onClearToken,
        onCopyEndpoint: options.onCopyEndpoint,
        onCopyToken: options.onCopyToken,
      }),
    ),
  });
}
