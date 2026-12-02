import { Plugin, PluginKey } from "@milkdown/prose/state";
import type { EditorView } from "@milkdown/prose/view";
import { $prose } from "@milkdown/utils";

import {
  createDocumentLinkSuggestionController,
  type DocumentLinkSuggestionContext,
  type DocumentLinkSuggestionProvider,
  type DocumentLinkSuggestionSnapshot,
} from "./document_link_suggestion_controller.ts";
import { findActiveWikilinkQuery } from "./wikilink_suggestion_contract.ts";

export type { DocumentLinkSuggestionSnapshot };

export interface CrepeWikilinkSuggestionPluginOptions {
  readonly workspaceHandle: string;
  readonly documentHandle: string;
  readonly readOnly: boolean;
  readonly provider: DocumentLinkSuggestionProvider;
}

export interface CrepeWikilinkSelectionInput {
  readonly workspaceHandle: string;
  readonly documentHandle: string;
  readonly blockText: string;
  readonly cursorOffset: number;
  readonly blockStart: number;
  readonly selectionEmpty: boolean;
  readonly readOnly: boolean;
  readonly parentNodeType: string;
  readonly activeMarkNames: readonly string[];
}

export interface WikilinkSuggestionCommit {
  readonly from: number;
  readonly to: number;
  readonly insertionText: string;
}

export interface DocumentLinkSuggestionPopupCallbacks {
  readonly onSelect: (index: number) => void;
  readonly onCommit: (index: number) => void;
}

export interface DocumentLinkSuggestionPopup {
  readonly element: HTMLElement;
  readonly render: (
    snapshot: DocumentLinkSuggestionSnapshot,
    anchor: Readonly<{ readonly left: number; readonly top: number }>,
  ) => void;
  readonly destroy: () => void;
}

const POPUP_ID = "cabinet-document-link-suggestions";

export function readCrepeWikilinkSuggestionContext(
  input: CrepeWikilinkSelectionInput,
): DocumentLinkSuggestionContext | undefined {
  if (
    input.readOnly
    || !input.selectionEmpty
    || input.parentNodeType === "code_block"
    || input.activeMarkNames.includes("code_inline")
  ) {
    return undefined;
  }
  const active = findActiveWikilinkQuery({
    source: input.blockText,
    cursor: input.cursorOffset,
    readOnly: input.readOnly,
  });
  if (!active) return undefined;
  return Object.freeze({
    workspaceHandle: input.workspaceHandle,
    documentHandle: input.documentHandle,
    from: input.blockStart + active.from,
    to: input.blockStart + active.to,
    normalizedQuery: active.normalizedQuery,
  });
}

export function createWikilinkSuggestionCommit(
  snapshot: DocumentLinkSuggestionSnapshot,
  currentContext: DocumentLinkSuggestionContext | undefined,
): WikilinkSuggestionCommit | undefined {
  if (
    snapshot.status !== "Ready"
    || snapshot.selectedIndex === undefined
    || !snapshot.context
    || !currentContext
    || !sameContext(snapshot.context, currentContext)
  ) {
    return undefined;
  }
  const selected = snapshot.candidates[snapshot.selectedIndex];
  if (snapshot.completeness === "BoundedMatchSet") return undefined;
  if (selected?.availability !== "Selectable") return undefined;
  return Object.freeze({
    from: currentContext.from,
    to: currentContext.to,
    insertionText: selected.insertionText,
  });
}

export function createDocumentLinkSuggestionPopup(
  ownerDocument: Document,
  callbacks: DocumentLinkSuggestionPopupCallbacks,
): DocumentLinkSuggestionPopup {
  const element = ownerDocument.createElement("div");
  element.id = POPUP_ID;
  element.className = "document-link-suggestion-popup";
  element.setAttribute("role", "listbox");
  element.setAttribute("aria-label", "연결할 문서");
  element.hidden = true;

  const optionIndex = (event: Event): number | undefined => {
    const target = event.target;
    if (!(target instanceof ownerDocument.defaultView!.Element)) return undefined;
    const option = target.closest<HTMLElement>("[data-suggestion-index]");
    const index = Number(option?.dataset.suggestionIndex);
    return Number.isInteger(index) ? index : undefined;
  };
  const onMouseMove = (event: Event): void => {
    const index = optionIndex(event);
    if (index !== undefined) callbacks.onSelect(index);
  };
  const onMouseDown = (event: Event): void => {
    const index = optionIndex(event);
    if (index === undefined) return;
    event.preventDefault();
    callbacks.onSelect(index);
    callbacks.onCommit(index);
  };
  element.addEventListener("mousemove", onMouseMove);
  element.addEventListener("mousedown", onMouseDown);

  return Object.freeze({
    element,
    render(snapshot, anchor) {
      element.style.left = `${Math.max(8, anchor.left)}px`;
      element.style.top = `${Math.max(8, anchor.top)}px`;
      element.replaceChildren();
      if (!isSuggestionPopupOpen(snapshot)) {
        element.hidden = true;
        return;
      }
      element.hidden = false;
      if (snapshot.status === "AwaitingQuery") {
        const message = ownerDocument.createElement("div");
        message.className = "document-link-suggestion-status";
        message.setAttribute("role", "status");
        message.textContent = "한글 입력 중입니다. 조합을 마치면 선택할 수 있습니다.";
        element.appendChild(message);
      } else if (snapshot.status !== "Ready") {
        const message = ownerDocument.createElement("div");
        message.className = "document-link-suggestion-status";
        message.setAttribute("role", "status");
        message.textContent = suggestionStatusLabel(snapshot.status);
        element.appendChild(message);
        return;
      }
      if (snapshot.status === "Ready" && snapshot.completeness !== "BoundedMatchSet"
          && snapshot.candidates.some(candidate => candidate.availability === "Ambiguous")) {
        const message = ownerDocument.createElement("div");
        message.className = "document-link-suggestion-status document-link-suggestion-warning";
        message.setAttribute("role", "status");
        message.textContent = "같은 제목의 문서가 있어 선택할 수 없습니다. 문서 제목을 구분해 주세요.";
        element.appendChild(message);
      }
      snapshot.candidates.forEach((candidate, index) => {
        const option = ownerDocument.createElement("div");
        option.id = `cabinet-document-link-option-${index}`;
        option.className = "document-link-suggestion-option";
        option.setAttribute("role", "option");
        option.dataset.suggestionIndex = String(index);
        option.setAttribute(
          "aria-selected",
          String(snapshot.selectedIndex === index),
        );
        option.setAttribute(
          "aria-disabled",
          String(snapshot.status === "AwaitingQuery" || candidate.availability !== "Selectable"),
        );
        const title = ownerDocument.createElement("span");
        title.className = "document-link-suggestion-title";
        title.textContent = candidate.title;
        option.appendChild(title);
        if (candidate.contextLabel) {
          const context = ownerDocument.createElement("span");
          context.className = "document-link-suggestion-context";
          context.textContent = candidate.contextLabel;
          option.appendChild(context);
        }
        if (candidate.availability === "Ambiguous") {
          const reason = ownerDocument.createElement("span");
          reason.className = "document-link-suggestion-reason";
          reason.textContent = snapshot.completeness === "BoundedMatchSet"
            ? "결과가 많습니다. 제목을 더 입력하세요"
            : "같은 제목의 문서가 여러 개 있습니다";
          option.appendChild(reason);
        }
        element.appendChild(option);
      });
    },
    destroy() {
      element.removeEventListener("mousemove", onMouseMove);
      element.removeEventListener("mousedown", onMouseDown);
      element.remove();
    },
  });
}

export function createCrepeWikilinkSuggestionPlugin(
  options: CrepeWikilinkSuggestionPluginOptions,
) {
  const pluginKey = new PluginKey("cabinet-wikilink-suggestion");
  return $prose(() => new Plugin({
    key: pluginKey,
    view: (editorView) => createSuggestionPluginView(editorView, options),
  }));
}

function createSuggestionPluginView(
  initialView: EditorView,
  options: CrepeWikilinkSuggestionPluginOptions,
): { readonly update: (view: EditorView) => void; readonly destroy: () => void } {
  let view = initialView;
  let composing = false;
  let compositionBlurred = false;
  let anchor = { left: 8, top: 8 };
  const popup = createDocumentLinkSuggestionPopup(view.dom.ownerDocument, {
    onSelect(index) {
      if (composing) return;
      void controller.dispatch({ type: "SelectionSelected", index });
    },
    onCommit(index) {
      if (composing) return;
      void controller.dispatch({ type: "SelectionSelected", index });
      commitCurrentSelection();
    },
  });
  (view.dom.parentElement ?? view.dom).appendChild(popup.element);
  const controller = createDocumentLinkSuggestionController(
    options.provider,
    (snapshot) => {
      popup.render(snapshot, anchor);
      updateEditorAccessibility(view, snapshot);
    },
  );
  const unsubscribeInvalidation = options.provider.subscribeInvalidation?.(
    () => {
      void controller.dispatch({ type: "CatalogInvalidated" });
    },
  );
  const ownerDocument = view.dom.ownerDocument;
  const ownerWindow = ownerDocument.defaultView;
  let viewportFrame: number | undefined;
  const onViewportChanged = (): void => {
    if (!ownerWindow || viewportFrame !== undefined) return;
    viewportFrame = ownerWindow.requestAnimationFrame(() => {
      viewportFrame = undefined;
      const snapshot = controller.snapshot();
      if (!isSuggestionPopupOpen(snapshot)) {
        return;
      }
      anchor = caretAnchor(view);
      popup.render(snapshot, anchor);
    });
  };
  ownerWindow?.addEventListener("resize", onViewportChanged);
  ownerDocument.addEventListener("scroll", onViewportChanged, true);

  const readCurrentContext = (): DocumentLinkSuggestionContext | undefined =>
    readContextFromEditorView(view, options);

  const evaluate = (): void => {
    const context = readCurrentContext();
    const snapshot = controller.snapshot();
    if (!context) {
      if (composing && !compositionBlurred && snapshot.status === "AwaitingQuery") {
        if (snapshot.context) void controller.dispatch({ type: "CompositionContextCleared" });
      } else if (snapshot.status !== "Closed") {
        void controller.dispatch({ type: "CaretLeftRange" });
      }
      return;
    }
    if (composing && compositionBlurred) return;
    anchor = caretAnchor(view);
    if (snapshot.context && sameContext(snapshot.context, context)) {
      popup.render(snapshot, anchor);
      return;
    }
    if (composing) {
      void controller.dispatch({ type: "CompositionQueryChanged", context });
    } else {
      void controller.dispatch({ type: snapshot.status === "Closed" ? "TriggerDetected" : "QueryChanged", context });
    }
  };

  const commitCurrentSelection = (): void => {
    const commit = createWikilinkSuggestionCommit(
      controller.snapshot(),
      readCurrentContext(),
    );
    if (!commit) return;
    view.dispatch(
      view.state.tr.insertText(commit.insertionText, commit.from, commit.to),
    );
    void controller.dispatch({ type: "CandidateCommitted" });
    view.focus();
  };

  const onKeyDown = (event: KeyboardEvent): void => {
    if (composing || event.isComposing) return;
    const snapshot = controller.snapshot();
    if (snapshot.status === "Closed" || snapshot.status === "AwaitingQuery") return;
    if (event.key === "Escape") {
      event.preventDefault();
      void controller.dispatch({ type: "Dismissed" });
      return;
    }
    if (snapshot.status !== "Ready") return;
    const movement = keyboardMovement(event.key);
    if (movement) {
      event.preventDefault();
      void controller.dispatch({ type: "SelectionMoved", movement });
      return;
    }
    if (event.key === "Enter" || event.key === "Tab") {
      event.preventDefault();
      commitCurrentSelection();
    }
  };
  const onCompositionStart = (): void => {
    composing = true;
    compositionBlurred = false;
    void controller.dispatch({ type: "CompositionStarted" });
  };
  const onCompositionEnd = (): void => {
    composing = false;
    if (compositionBlurred) {
      void controller.dispatch({ type: "Dismissed" });
      return;
    }
    const context = readCurrentContext();
    if (context) {
      void controller.dispatch({ type: "CompositionEnded", context });
    } else {
      void controller.dispatch({ type: "CaretLeftRange" });
    }
  };
  const onBlur = (): void => {
    if (composing) compositionBlurred = true;
    void controller.dispatch({ type: "Dismissed" });
  };
  view.dom.addEventListener("keydown", onKeyDown, { capture: true });
  view.dom.addEventListener("compositionstart", onCompositionStart);
  view.dom.addEventListener("compositionend", onCompositionEnd);
  view.dom.addEventListener("blur", onBlur);
  evaluate();

  return Object.freeze({
    update(nextView) {
      view = nextView;
      evaluate();
    },
    destroy() {
      unsubscribeInvalidation?.();
      ownerWindow?.removeEventListener("resize", onViewportChanged);
      ownerDocument.removeEventListener("scroll", onViewportChanged, true);
      if (viewportFrame !== undefined) {
        ownerWindow?.cancelAnimationFrame(viewportFrame);
        viewportFrame = undefined;
      }
      view.dom.removeEventListener("keydown", onKeyDown, { capture: true });
      view.dom.removeEventListener("compositionstart", onCompositionStart);
      view.dom.removeEventListener("compositionend", onCompositionEnd);
      view.dom.removeEventListener("blur", onBlur);
      void controller.dispatch({ type: "EditorDestroyed" });
      restoreEditorAccessibility(view);
      popup.destroy();
    },
  });
}

function readContextFromEditorView(
  view: EditorView,
  options: CrepeWikilinkSuggestionPluginOptions,
): DocumentLinkSuggestionContext | undefined {
  const selection = view.state.selection;
  const resolved = selection.$from;
  return readCrepeWikilinkSuggestionContext({
    workspaceHandle: options.workspaceHandle,
    documentHandle: options.documentHandle,
    blockText: resolved.parent.textContent,
    cursorOffset: resolved.parentOffset,
    blockStart: resolved.start(),
    selectionEmpty: selection.empty,
    readOnly: options.readOnly || !view.editable,
    parentNodeType: resolved.parent.type.name,
    activeMarkNames: resolved.marks().map((mark) => mark.type.name),
  });
}

function caretAnchor(view: EditorView): { readonly left: number; readonly top: number } {
  try {
    const coordinates = view.coordsAtPos(view.state.selection.from);
    return { left: coordinates.left, top: coordinates.bottom + 6 };
  } catch {
    return { left: 8, top: 8 };
  }
}

function keyboardMovement(
  key: string,
): "Next" | "Previous" | "First" | "Last" | undefined {
  if (key === "ArrowDown") return "Next";
  if (key === "ArrowUp") return "Previous";
  if (key === "Home") return "First";
  if (key === "End") return "Last";
  return undefined;
}

function suggestionStatusLabel(
  status: DocumentLinkSuggestionSnapshot["status"],
): string {
  if (status === "Loading") return "문서를 찾는 중입니다";
  if (status === "Empty") return "일치하는 문서가 없습니다";
  if (status === "Failed") return "문서 목록을 불러오지 못했습니다";
  return "";
}

function sameContext(
  left: DocumentLinkSuggestionContext,
  right: DocumentLinkSuggestionContext,
): boolean {
  return left.workspaceHandle === right.workspaceHandle
    && left.documentHandle === right.documentHandle
    && left.from === right.from
    && left.to === right.to
    && left.normalizedQuery === right.normalizedQuery;
}

function updateEditorAccessibility(
  view: EditorView,
  snapshot: DocumentLinkSuggestionSnapshot,
): void {
  const open = isSuggestionPopupOpen(snapshot);
  view.dom.setAttribute("aria-expanded", String(open));
  view.dom.setAttribute("aria-controls", POPUP_ID);
  view.dom.setAttribute("aria-autocomplete", "list");
  if (snapshot.status === "Ready" && snapshot.selectedIndex !== undefined) {
    view.dom.setAttribute(
      "aria-activedescendant",
      `cabinet-document-link-option-${snapshot.selectedIndex}`,
    );
  } else {
    view.dom.removeAttribute("aria-activedescendant");
  }
}

function isSuggestionPopupOpen(snapshot: DocumentLinkSuggestionSnapshot): boolean {
  return snapshot.status !== "Closed" && (snapshot.status !== "AwaitingQuery" || snapshot.context !== undefined);
}

function restoreEditorAccessibility(view: EditorView): void {
  view.dom.removeAttribute("aria-expanded");
  view.dom.removeAttribute("aria-controls");
  view.dom.removeAttribute("aria-autocomplete");
  view.dom.removeAttribute("aria-activedescendant");
}
