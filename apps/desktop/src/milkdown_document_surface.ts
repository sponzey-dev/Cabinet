import { Editor, defaultValueCtx, rootCtx } from "@milkdown/core";
import { listener, listenerCtx } from "@milkdown/plugin-listener";
import { clipboard } from "@milkdown/plugin-clipboard";
import { history } from "@milkdown/plugin-history";
import {
  commonmark,
  toggleEmphasisCommand,
  toggleStrongCommand,
  wrapInBulletListCommand,
  wrapInHeadingCommand,
} from "@milkdown/preset-commonmark";
import { gfm, insertTableCommand } from "@milkdown/preset-gfm";
import { callCommand, getMarkdown, insert, replaceAll } from "@milkdown/utils";
import {
  applyMarkdownFormattingCommand,
  type MarkdownFormattingCommand,
} from "@sponzey-cabinet/editor";

import {
  type DocumentEditorSurfaceAdapter,
  type DocumentEditorSurfaceLifecycleState,
} from "./document_editor_surface_contract.ts";
import {
  createMilkdownCabinetSyntaxActionBridge,
  type MilkdownCabinetSyntaxActionBridgeCallbacks,
  type MilkdownCabinetSyntaxActionRequest,
  type MilkdownCabinetSyntaxActionResult,
} from "./milkdown_cabinet_action_bridge.ts";
import {
  createMilkdownCabinetSyntaxPresentation,
  presentCabinetMarkdownForEditorWithRegistry,
  restoreCabinetMarkdownSyntax,
  restoreCabinetMarkdownSyntaxWithRegistry,
  type MilkdownCabinetAssetImageRegistryEntry,
  type MilkdownCabinetReferenceResolution,
  type MilkdownCabinetSyntaxPresentation,
} from "./milkdown_cabinet_syntax_contract.ts";
import type {
  DocumentLinkSuggestionProvider,
} from "./document_link_suggestion_controller.ts";

export type MilkdownAdapterLifecycleEvent =
  | "MountRequested"
  | "MountSucceeded"
  | "MountFailed"
  | "ExternalBodyReceived"
  | "UpdateApplied"
  | "DestroyRequested";

export const MILKDOWN_REPLACE_DOCUMENT_EVENT = "cabinet:replace-milkdown-document";

export interface MilkdownReplaceDocumentDetail {
  readonly body: string;
}

const mountedMilkdownInputPorts = new WeakMap<EventTarget, (body: string) => void>();

export function isMilkdownDocumentReplacementReady(target: EventTarget): boolean {
  return mountedMilkdownInputPorts.has(target);
}

export function registerMilkdownDocumentReplacementPort(
  target: EventTarget,
  replace: (body: string) => void,
): void {
  mountedMilkdownInputPorts.set(target, replace);
}

export function unregisterMilkdownDocumentReplacementPort(target: EventTarget): void {
  mountedMilkdownInputPorts.delete(target);
}

export function requestMilkdownDocumentReplacement(
  target: EventTarget,
  body: string,
  createEvent: (detail: MilkdownReplaceDocumentDetail) => Event = (detail) =>
    new CustomEvent(MILKDOWN_REPLACE_DOCUMENT_EVENT, { detail }),
): boolean {
  const inputPort = mountedMilkdownInputPorts.get(target);
  if (inputPort) {
    inputPort(body);
    return true;
  }
  return target.dispatchEvent(createEvent({ body }));
}

export interface MilkdownAdapterLifecycleTransition {
  readonly state: DocumentEditorSurfaceLifecycleState;
}

export interface MilkdownDocumentSurfaceAdapterOptions {
  readonly body: string;
  readonly documentId?: string;
  readonly revision: number;
  readonly readOnly: boolean;
  readonly onMarkdownChange: (body: string, revision: number) => void;
  readonly onInlineImageCreated?: (editorMarkdown: string, revision: number) => void;
  readonly cabinetSyntax?: MilkdownDocumentSurfaceCabinetSyntaxOptions;
  readonly documentLinkSuggestions?: MilkdownDocumentLinkSuggestionOptions;
}

export interface MilkdownDocumentLinkSuggestionOptions {
  readonly workspaceHandle: string;
  readonly documentHandle: string;
  readonly provider: DocumentLinkSuggestionProvider;
}

export interface MilkdownDocumentSurfaceCabinetSyntaxOptions {
  readonly resolveDocumentLabel: (target: string) => MilkdownCabinetReferenceResolution;
  readonly resolveAssetLabel: (assetId: string) => MilkdownCabinetReferenceResolution;
  readonly resolveAssetPreviewDataUrl?: (assetId: string) => string | undefined;
  readonly actions: MilkdownCabinetSyntaxActionBridgeCallbacks;
}

export interface MilkdownDocumentSurfaceAdapter extends DocumentEditorSurfaceAdapter {
  readonly editorRuntimeKind?: "milkdown-core" | "milkdown-crepe";
  readonly currentBody: string;
  readonly currentRevision: number;
  readonly lastExportStatus: MilkdownMarkdownExportStatus;
  readonly lastExportErrorCode?: MilkdownMarkdownExportErrorCode;
  readonly cabinetSyntaxPresentation: MilkdownCabinetSyntaxPresentation;
  readonly mount: (root: HTMLElement) => Promise<void>;
  readonly exportMarkdown: () => string;
  readonly executeFormattingCommand: (
    command: MarkdownFormattingCommand,
  ) => MilkdownFormattingCommandResult;
  readonly handleCabinetSyntaxAction: (
    request: MilkdownCabinetSyntaxActionRequest,
  ) => MilkdownCabinetSyntaxActionResult;
  readonly openSourceEditorForRecovery: () => MilkdownCabinetSyntaxActionResult;
  readonly destroy: () => Promise<void>;
}

export type MilkdownMarkdownExportStatus = "NotRequested" | "Succeeded" | "Failed";
export type MilkdownMarkdownExportErrorCode = "DOCUMENT_EDITOR_EXPORT_FAILED";

export interface MilkdownFormattingCommandResult {
  readonly status: "Handled" | "FallbackRequired" | "Rejected";
  readonly command: MarkdownFormattingCommand;
}

export function transitionMilkdownAdapterLifecycle(
  state: DocumentEditorSurfaceLifecycleState,
  event: MilkdownAdapterLifecycleEvent,
): MilkdownAdapterLifecycleTransition {
  if (state === "Destroyed") return { state: "Destroyed" };

  switch (event) {
    case "MountRequested":
      return { state: state === "Idle" ? "Mounting" : state };
    case "MountSucceeded":
      return { state: state === "Mounting" ? "Ready" : state };
    case "MountFailed":
      return { state: "Failed" };
    case "ExternalBodyReceived":
      return { state: state === "Ready" ? "Updating" : state };
    case "UpdateApplied":
      return { state: state === "Updating" ? "Ready" : state };
    case "DestroyRequested":
      return { state: "Destroyed" };
  }
}

export function createMilkdownDocumentSurfaceAdapter(
  options: MilkdownDocumentSurfaceAdapterOptions,
): MilkdownDocumentSurfaceAdapter {
  let lifecycleState: DocumentEditorSurfaceLifecycleState = "Idle";
  let currentBody = restoreCabinetMarkdownSyntax(options.body);
  let currentPresentation = presentEditorMarkdown(currentBody, options.cabinetSyntax);
  let currentPresentedBody = currentPresentation.markdown;
  let currentAssetImageRegistry = currentPresentation.assetImageRegistry;
  let currentRevision = options.revision;
  let lastExportStatus: MilkdownMarkdownExportStatus = "NotRequested";
  let lastExportErrorCode: MilkdownMarkdownExportErrorCode | undefined;
  let editor: Editor | undefined;
  let mountedRoot: HTMLElement | undefined;
  let inputReplacementInProgress = false;
  const cabinetSyntax = options.cabinetSyntax;
  const replaceDocumentInput = (body: string): void => {
    if (!editor || lifecycleState !== "Ready") return;
    const restoredBody = restoreCabinetMarkdownSyntax(body);
    if (restoredBody === currentBody) return;
    const presentation = presentEditorMarkdown(restoredBody, cabinetSyntax);
    inputReplacementInProgress = true;
    try {
      editor.action(replaceAll(presentation.markdown, true));
      currentBody = restoredBody;
      currentPresentation = presentation;
      currentPresentedBody = presentation.markdown;
      currentAssetImageRegistry = presentation.assetImageRegistry;
      currentRevision += 1;
      options.onMarkdownChange(restoredBody, currentRevision);
    } finally {
      inputReplacementInProgress = false;
    }
  };
  const replaceDocumentListener = (event: Event): void => {
    const detail = (event as Event & { readonly detail?: unknown }).detail;
    if (event.type !== MILKDOWN_REPLACE_DOCUMENT_EVENT
      || typeof detail !== "object"
      || detail === null
      || !("body" in detail)
      || typeof detail.body !== "string") return;
    replaceDocumentInput(detail.body);
  };
  const cabinetSyntaxActionBridge = cabinetSyntax
    ? createMilkdownCabinetSyntaxActionBridge(cabinetSyntax.actions)
    : undefined;

  return {
    surfaceKind: "milkdown",
    editorRuntimeKind: "milkdown-core",
    get lifecycleState() {
      return lifecycleState;
    },
    get currentBody() {
      return currentBody;
    },
    get currentRevision() {
      return currentRevision;
    },
    get lastExportStatus() {
      return lastExportStatus;
    },
    get lastExportErrorCode() {
      return lastExportErrorCode;
    },
    get cabinetSyntaxPresentation() {
      if (!cabinetSyntax) {
        return { tokens: [], fallbacks: [] };
      }
      return createMilkdownCabinetSyntaxPresentation({
        source: currentBody,
        resolveDocumentLabel: cabinetSyntax.resolveDocumentLabel,
        resolveAssetLabel: cabinetSyntax.resolveAssetLabel,
      });
    },
    handleCabinetSyntaxAction(request) {
      if (!cabinetSyntaxActionBridge) {
        return { status: "Rejected", errorCode: "CABINET_SYNTAX_ACTION_MISSING_SOURCE_RANGE" };
      }
      return cabinetSyntaxActionBridge.handleAction(request);
    },
    async mount(root) {
      if (lifecycleState === "Destroyed") return;
      if (editor) return;
      lifecycleState = transitionMilkdownAdapterLifecycle(lifecycleState, "MountRequested").state;

      try {
        editor = await Editor
          .make()
          .config((ctx) => {
            ctx.set(rootCtx, root);
            ctx.set(defaultValueCtx, currentPresentedBody);
            ctx.get(listenerCtx).markdownUpdated((_, markdown) => {
              const restoredMarkdown = restoreCabinetMarkdownSyntaxWithRegistry(markdown, currentAssetImageRegistry, currentBody);
              if (inputReplacementInProgress || restoredMarkdown === currentBody) return;
              currentBody = restoredMarkdown;
              currentPresentation = presentEditorMarkdown(restoredMarkdown, cabinetSyntax);
              currentPresentedBody = currentPresentation.markdown;
              currentAssetImageRegistry = currentPresentation.assetImageRegistry;
              currentRevision += 1;
              options.onMarkdownChange(restoredMarkdown, currentRevision);
            });
          })
          .use(commonmark)
          .use(gfm)
          .use(history)
          .use(clipboard)
          .use(listener)
          .create();
        mountedRoot = root;
        mountedRoot.addEventListener(MILKDOWN_REPLACE_DOCUMENT_EVENT, replaceDocumentListener);
        lifecycleState = transitionMilkdownAdapterLifecycle(lifecycleState, "MountSucceeded").state;
        registerMilkdownDocumentReplacementPort(mountedRoot, replaceDocumentInput);
        mountedRoot.setAttribute("data-milkdown-runtime-ready", "true");
      } catch (error) {
        mountedRoot?.removeAttribute("data-milkdown-runtime-ready");
        editor = undefined;
        lifecycleState = transitionMilkdownAdapterLifecycle(lifecycleState, "MountFailed").state;
      }
    },
    exportMarkdown() {
      if (!editor || lifecycleState === "Destroyed" || lifecycleState === "Failed") {
        return currentBody;
      }
      try {
        const exported = restoreCabinetMarkdownSyntaxWithRegistry(
          editor.action(getMarkdown()),
          currentAssetImageRegistry,
          currentBody,
        );
        lastExportStatus = "Succeeded";
        lastExportErrorCode = undefined;
        return exported;
      } catch {
        lastExportStatus = "Failed";
        lastExportErrorCode = "DOCUMENT_EDITOR_EXPORT_FAILED";
        return currentBody;
      }
    },
    executeFormattingCommand(command) {
      if (!editor || lifecycleState !== "Ready") {
        return { status: "FallbackRequired", command };
      }

      try {
        if (command === "wikilink") {
          const nextBody = applyMarkdownFormattingCommand(currentBody, command);
          editor.action(replaceAll(nextBody, true));
          lastExportStatus = "Succeeded";
          lastExportErrorCode = undefined;
          currentBody = nextBody;
          currentPresentation = presentEditorMarkdown(nextBody, cabinetSyntax);
          currentPresentedBody = currentPresentation.markdown;
          currentAssetImageRegistry = currentPresentation.assetImageRegistry;
          currentRevision += 1;
          options.onMarkdownChange(nextBody, currentRevision);
          return { status: "Handled", command };
        }
        const handled = executeMilkdownFormattingCommand(editor, command);
        if (!handled) return { status: "FallbackRequired", command };
        const exported = restoreCabinetMarkdownSyntaxWithRegistry(
          editor.action(getMarkdown()),
          currentAssetImageRegistry,
          currentBody,
        );
        lastExportStatus = "Succeeded";
        lastExportErrorCode = undefined;
        if (exported !== currentBody) {
          currentBody = exported;
          currentPresentation = presentEditorMarkdown(exported, cabinetSyntax);
          currentPresentedBody = currentPresentation.markdown;
          currentAssetImageRegistry = currentPresentation.assetImageRegistry;
          currentRevision += 1;
          options.onMarkdownChange(exported, currentRevision);
        }
        return { status: "Handled", command };
      } catch {
        lastExportStatus = "Failed";
        lastExportErrorCode = "DOCUMENT_EDITOR_EXPORT_FAILED";
        return { status: "Rejected", command };
      }
    },
    openSourceEditorForRecovery() {
      if (!cabinetSyntaxActionBridge) {
        return { status: "Rejected", errorCode: "CABINET_SYNTAX_ACTION_MISSING_SOURCE_RANGE" };
      }
      return cabinetSyntaxActionBridge.handleAction({
        action: "OpenSourceEditor",
        fallback: {
          reason: "uncertain_source",
          sourceRange: { start: 0, end: currentBody.length },
          action: "OpenSourceEditor",
          userFacingMarkup: "<span>지원되지 않는 블록</span>",
        },
      });
    },
    applyMarkdownBody(body, revision) {
      if (lifecycleState === "Destroyed") return;
      const restoredBody = restoreCabinetMarkdownSyntax(body);
      const presentation = presentEditorMarkdown(restoredBody, cabinetSyntax);
      const presentedBody = presentation.markdown;
      if (restoredBody === currentBody && revision === currentRevision && presentedBody === currentPresentedBody) return;
      const canonicalChanged = restoredBody !== currentBody || revision !== currentRevision;
      currentBody = restoredBody;
      currentPresentedBody = presentedBody;
      currentAssetImageRegistry = presentation.assetImageRegistry;
      if (canonicalChanged) currentRevision = revision;
      if (!editor) return;

      lifecycleState = transitionMilkdownAdapterLifecycle(lifecycleState, "ExternalBodyReceived").state;
      editor.action(replaceAll(presentedBody, true));
      lifecycleState = transitionMilkdownAdapterLifecycle(lifecycleState, "UpdateApplied").state;
    },
    focus() {
      if (lifecycleState === "Destroyed") return;
    },
    async destroy() {
      lifecycleState = transitionMilkdownAdapterLifecycle(lifecycleState, "DestroyRequested").state;
      mountedRoot?.removeEventListener(MILKDOWN_REPLACE_DOCUMENT_EVENT, replaceDocumentListener);
      if (mountedRoot) unregisterMilkdownDocumentReplacementPort(mountedRoot);
      mountedRoot?.removeAttribute("data-milkdown-runtime-ready");
      mountedRoot = undefined;
      const currentEditor = editor;
      editor = undefined;
      if (currentEditor) {
        await currentEditor.destroy(true);
      }
    },
  };
}

function presentEditorMarkdown(
  body: string,
  cabinetSyntax: MilkdownDocumentSurfaceCabinetSyntaxOptions | undefined,
): Readonly<{ readonly markdown: string; readonly assetImageRegistry: readonly MilkdownCabinetAssetImageRegistryEntry[] }> {
  return presentCabinetMarkdownForEditorWithRegistry(body, {
    resolveAssetPreviewDataUrl: cabinetSyntax?.resolveAssetPreviewDataUrl,
  });
}

function executeMilkdownFormattingCommand(
  editor: Editor,
  command: MarkdownFormattingCommand,
): boolean {
  switch (command) {
    case "heading":
      return editor.action(callCommand(wrapInHeadingCommand.key, 1));
    case "bold":
      return editor.action(callCommand(toggleStrongCommand.key));
    case "italic":
      return editor.action(callCommand(toggleEmphasisCommand.key));
    case "link":
      editor.action(insert("[링크](https://example.com)", true));
      return true;
    case "wikilink":
      return false;
    case "list":
      return editor.action(callCommand(wrapInBulletListCommand.key));
    case "checklist":
      editor.action(insert("- [ ] 할 일"));
      return true;
    case "table":
      return editor.action(callCommand(insertTableCommand.key, { row: 3, col: 3 }));
  }
}
