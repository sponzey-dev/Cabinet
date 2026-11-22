import { Crepe, CrepeFeature } from "@milkdown/crepe";
import {
  toggleEmphasisCommand,
  toggleStrongCommand,
  wrapInBulletListCommand,
  wrapInHeadingCommand,
} from "@milkdown/preset-commonmark";
import { insertTableCommand } from "@milkdown/preset-gfm";
import { callCommand, insert, replaceAll } from "@milkdown/utils";
import {
  applyMarkdownFormattingCommand,
  type MarkdownFormattingCommand,
} from "@sponzey-cabinet/editor";
import {
  hasEditorBlobImageReference,
} from "./document_inline_image_auto_registration.ts";

import {
  type DocumentEditorSurfaceAdapter,
  type DocumentEditorSurfaceLifecycleState,
} from "./document_editor_surface_contract.ts";
import {
  registerMilkdownDocumentReplacementPort,
  type MilkdownDocumentSurfaceAdapter,
  type MilkdownDocumentSurfaceCabinetSyntaxOptions,
  type MilkdownDocumentLinkSuggestionOptions,
  unregisterMilkdownDocumentReplacementPort,
} from "./milkdown_document_surface.ts";
import {
  createCrepeWikilinkSuggestionPlugin,
} from "./crepe_wikilink_suggestion_plugin.ts";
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

export type CrepeAdapterLifecycleEvent =
  | "MountRequested"
  | "MountSucceeded"
  | "MountFailed"
  | "ExternalBodyReceived"
  | "UpdateApplied"
  | "DestroyRequested";

export interface CrepeAdapterLifecycleTransition {
  readonly state: DocumentEditorSurfaceLifecycleState;
}

export interface CrepeDocumentSurfaceAdapterOptions {
  readonly body: string;
  readonly documentId?: string;
  readonly revision: number;
  readonly readOnly: boolean;
  readonly onMarkdownChange: (body: string, revision: number) => void;
  readonly onInlineImageCreated?: (editorMarkdown: string, revision: number) => void;
  readonly cabinetSyntax?: CrepeDocumentSurfaceCabinetSyntaxOptions;
  readonly documentLinkSuggestions?: MilkdownDocumentLinkSuggestionOptions;
}

export interface CrepeDocumentSurfaceCabinetSyntaxOptions {
  readonly resolveDocumentLabel: (target: string) => MilkdownCabinetReferenceResolution;
  readonly resolveAssetLabel: (assetId: string) => MilkdownCabinetReferenceResolution;
  readonly resolveAssetPreviewDataUrl?: (assetId: string) => string | undefined;
  readonly actions: MilkdownCabinetSyntaxActionBridgeCallbacks;
}

export interface CrepeDocumentSurfaceAdapter extends DocumentEditorSurfaceAdapter, MilkdownDocumentSurfaceAdapter {
  readonly editorRuntimeKind: "milkdown-crepe";
  readonly currentBody: string;
  readonly currentRevision: number;
  readonly lastExportStatus: CrepeMarkdownExportStatus;
  readonly lastExportErrorCode?: CrepeMarkdownExportErrorCode;
  readonly mount: (root: HTMLElement) => Promise<void>;
  readonly exportMarkdown: () => string;
  readonly executeFormattingCommand: (
    command: MarkdownFormattingCommand,
  ) => CrepeFormattingCommandResult;
  readonly handleCabinetSyntaxAction: (
    request: MilkdownCabinetSyntaxActionRequest,
  ) => MilkdownCabinetSyntaxActionResult;
  readonly openSourceEditorForRecovery: () => MilkdownCabinetSyntaxActionResult;
  readonly destroy: () => Promise<void>;
}

export type CrepeMarkdownExportStatus = "NotRequested" | "Succeeded" | "Failed";
export type CrepeMarkdownExportErrorCode = "DOCUMENT_EDITOR_EXPORT_FAILED";

export const SUPPORTED_CREPE_FORMATTING_COMMANDS: readonly MarkdownFormattingCommand[] = Object.freeze([
  "heading",
  "bold",
  "italic",
  "link",
  "wikilink",
  "list",
  "checklist",
  "table",
]);

export interface CrepeFormattingCommandResult {
  readonly status: "Handled" | "FallbackRequired" | "Rejected";
  readonly command: MarkdownFormattingCommand;
}

export function transitionCrepeAdapterLifecycle(
  state: DocumentEditorSurfaceLifecycleState,
  event: CrepeAdapterLifecycleEvent,
): CrepeAdapterLifecycleTransition {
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

export function createCrepeDocumentSurfaceAdapter(
  options: CrepeDocumentSurfaceAdapterOptions,
): CrepeDocumentSurfaceAdapter {
  let lifecycleState: DocumentEditorSurfaceLifecycleState = "Idle";
  let currentBody = restoreCabinetMarkdownSyntax(options.body);
  let currentPresentation = presentEditorMarkdown(currentBody, options.cabinetSyntax);
  let currentPresentedBody = currentPresentation.markdown;
  let currentAssetImageRegistry = currentPresentation.assetImageRegistry;
  let currentRevision = options.revision;
  let lastExportStatus: CrepeMarkdownExportStatus = "NotRequested";
  let lastExportErrorCode: CrepeMarkdownExportErrorCode | undefined;
  let crepe: Crepe | undefined;
  let mountedRoot: HTMLElement | undefined;
  let inputReplacementInProgress = false;
  const cabinetSyntax = options.cabinetSyntax;
  const replaceDocumentInput = (body: string): void => {
    if (!crepe || lifecycleState !== "Ready") return;
    const restoredBody = restoreCabinetMarkdownSyntax(body);
    if (restoredBody === currentBody) return;
    const presentation = presentEditorMarkdown(restoredBody, cabinetSyntax);
    inputReplacementInProgress = true;
    try {
      crepe.editor.action(replaceAll(presentation.markdown, true));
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
  const cabinetSyntaxActionBridge = cabinetSyntax
    ? createMilkdownCabinetSyntaxActionBridge(cabinetSyntax.actions)
    : undefined;

  return {
    surfaceKind: "milkdown",
    editorRuntimeKind: "milkdown-crepe",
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
    get cabinetSyntaxPresentation(): MilkdownCabinetSyntaxPresentation {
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
      if (crepe) return;
      lifecycleState = transitionCrepeAdapterLifecycle(lifecycleState, "MountRequested").state;

      try {
        const nextCrepe = new Crepe({
          root,
          defaultValue: currentPresentedBody,
          features: {
            [CrepeFeature.AI]: false,
            [CrepeFeature.ImageBlock]: true,
            [CrepeFeature.TopBar]: false,
          },
        });
        nextCrepe.setReadonly(options.readOnly);
        const wikilinkSuggestionPlugin = options.documentLinkSuggestions
          ? createCrepeWikilinkSuggestionPlugin({
              ...options.documentLinkSuggestions,
              readOnly: options.readOnly,
            })
          : undefined;
        if (wikilinkSuggestionPlugin) {
          nextCrepe.editor.use(wikilinkSuggestionPlugin);
        }
        nextCrepe.on((listener) => {
          listener.markdownUpdated((_, markdown) => {
            if (inputReplacementInProgress) return;
            if (hasEditorBlobImageReference(markdown) && options.onInlineImageCreated) {
              options.onInlineImageCreated(markdown, currentRevision + 1);
              return;
            }
            const restoredMarkdown = restoreCabinetMarkdownSyntaxWithRegistry(markdown, currentAssetImageRegistry, currentBody);
            if (restoredMarkdown === currentBody) return;
            currentBody = restoredMarkdown;
            currentPresentation = presentEditorMarkdown(restoredMarkdown, cabinetSyntax);
            currentPresentedBody = currentPresentation.markdown;
            currentAssetImageRegistry = currentPresentation.assetImageRegistry;
            currentRevision += 1;
            options.onMarkdownChange(restoredMarkdown, currentRevision);
          });
        });
        await nextCrepe.create();
        crepe = nextCrepe;
        lifecycleState = transitionCrepeAdapterLifecycle(lifecycleState, "MountSucceeded").state;
        mountedRoot = root;
        registerMilkdownDocumentReplacementPort(mountedRoot, replaceDocumentInput);
        mountedRoot.setAttribute("data-milkdown-runtime-ready", "true");
      } catch {
        crepe = undefined;
        lifecycleState = transitionCrepeAdapterLifecycle(lifecycleState, "MountFailed").state;
      }
    },
    exportMarkdown() {
      if (!crepe || lifecycleState === "Destroyed" || lifecycleState === "Failed") {
        return currentBody;
      }
      try {
        const exported = restoreCabinetMarkdownSyntaxWithRegistry(
          crepe.getMarkdown(),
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
      if (!crepe || lifecycleState !== "Ready") {
        return { status: "FallbackRequired", command };
      }

      try {
        if (command === "wikilink") {
          const nextBody = applyMarkdownFormattingCommand(currentBody, command);
          crepe.editor.action(replaceAll(nextBody, true));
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
        const handled = executeCrepeFormattingCommand(crepe, command);
        if (!handled) return { status: "FallbackRequired", command };
        const exported = restoreCabinetMarkdownSyntaxWithRegistry(
          crepe.getMarkdown(),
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
      currentPresentation = presentation;
      currentPresentedBody = presentedBody;
      currentAssetImageRegistry = presentation.assetImageRegistry;
      if (canonicalChanged) currentRevision = revision;
      if (!crepe) return;

      lifecycleState = transitionCrepeAdapterLifecycle(lifecycleState, "ExternalBodyReceived").state;
      crepe.editor.action(replaceAll(presentedBody, true));
      lifecycleState = transitionCrepeAdapterLifecycle(lifecycleState, "UpdateApplied").state;
    },
    focus() {
      if (lifecycleState === "Destroyed") return;
    },
    async destroy() {
      lifecycleState = transitionCrepeAdapterLifecycle(lifecycleState, "DestroyRequested").state;
      if (mountedRoot) unregisterMilkdownDocumentReplacementPort(mountedRoot);
      mountedRoot?.removeAttribute("data-milkdown-runtime-ready");
      mountedRoot = undefined;
      const currentCrepe = crepe;
      crepe = undefined;
      if (currentCrepe) {
        await currentCrepe.destroy();
      }
    },
  };
}

function presentEditorMarkdown(
  body: string,
  cabinetSyntax: CrepeDocumentSurfaceCabinetSyntaxOptions | undefined,
): Readonly<{ readonly markdown: string; readonly assetImageRegistry: readonly MilkdownCabinetAssetImageRegistryEntry[] }> {
  return presentCabinetMarkdownForEditorWithRegistry(body, {
    resolveAssetPreviewDataUrl: cabinetSyntax?.resolveAssetPreviewDataUrl,
  });
}

function executeCrepeFormattingCommand(
  crepe: Crepe,
  command: MarkdownFormattingCommand,
): boolean {
  switch (command) {
    case "heading":
      return crepe.editor.action(callCommand(wrapInHeadingCommand.key, 1));
    case "bold":
      return crepe.editor.action(callCommand(toggleStrongCommand.key));
    case "italic":
      return crepe.editor.action(callCommand(toggleEmphasisCommand.key));
    case "link":
      crepe.editor.action(insert("[링크](https://example.com)", true));
      return true;
    case "wikilink":
      return false;
    case "list":
      return crepe.editor.action(callCommand(wrapInBulletListCommand.key));
    case "checklist":
      crepe.editor.action(insert("- [ ] 할 일"));
      return true;
    case "table":
      return crepe.editor.action(callCommand(insertTableCommand.key, { row: 3, col: 3 }));
  }
}
