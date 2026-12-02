import React from "react";
import { flushSync } from "react-dom";

import type { EditorSourceRange } from "@sponzey-cabinet/editor";
import { mountCodeMirrorDocumentEditor, type CodeMirrorDocumentEditor } from "./codemirror_document_editor.ts";
import { handleModalKeyboard } from "./modal_keyboard_policy.ts";

export interface ReactDocumentSourceEditorControllerProps {
  /** Current canonical Markdown body used to start a fresh modal draft. */
  readonly body: string;
  /** Called once with the complete draft only after explicit apply. */
  readonly onApply: (body: string) => void | Promise<void>;
}

type SourceApplyState = "Idle" | "Applying" | "Failed";

interface ReactDocumentSourceEditorControllerState {
  readonly open: boolean;
  readonly draft: string;
  readonly applyState: SourceApplyState;
}

export class ReactDocumentSourceEditorController extends React.Component<
  ReactDocumentSourceEditorControllerProps,
  ReactDocumentSourceEditorControllerState
> {
  readonly #action = React.createRef<HTMLButtonElement>();
  #applying = false;
  #disposed = false;
  #cancelScheduledApply?: () => void;

  state: ReactDocumentSourceEditorControllerState = {
    open: false,
    draft: this.props.body,
    applyState: "Idle",
  };

  /** Opens a fresh draft; source fallback ranges are accepted without exposing editor coordinates. */
  open(_range?: EditorSourceRange): void {
    if (this.#applying || this.#disposed) return;
    this.setState({ open: true, draft: this.props.body, applyState: "Idle" });
  }

  componentDidUpdate(
    _previousProps: ReactDocumentSourceEditorControllerProps,
    previousState: ReactDocumentSourceEditorControllerState,
  ): void {
    if (previousState.open && !this.state.open) {
      this.#applying = false;
      this.#action.current?.focus();
    }
  }

  componentWillUnmount(): void {
    this.#disposed = true;
    this.#cancelScheduledApply?.();
  }

  readonly #applyDraft = (): void => {
    if (this.#applying || this.#disposed || !this.state.open) return;
    const canonicalBody = this.props.body;
    const onApply = this.props.onApply;
    this.#applying = true;
    flushSync(() => this.setState({ applyState: "Applying" }));
    const draft = this.state.draft;
    this.#cancelScheduledApply = afterSourceApplyPaint(this.#action.current?.ownerDocument.defaultView, () => {
      this.#cancelScheduledApply = undefined;
      if (this.#disposed) return;
      if (this.props.body !== canonicalBody) {
        this.#applyFailed();
        return;
      }
      void Promise.resolve().then(() => onApply(draft)).then(() => {
        if (!this.#disposed) this.setState({ open: false, applyState: "Idle" });
      }, () => this.#applyFailed());
    });
  };

  readonly #applyFailed = (): void => {
    if (this.#disposed) return;
    this.setState({ applyState: "Failed" }, () => { this.#applying = false; });
  };

  readonly #cancel = (): void => {
    if (!this.#applying) this.setState({ open: false, applyState: "Idle" });
  };

  render(): React.ReactNode {
    const e = React.createElement;
    return e(
      React.Fragment,
      null,
      e(
        "button",
        {
          ref: this.#action,
          type: "button",
          className: "formatting-command source-edit-action",
          "data-action": "open-markdown-source",
          "aria-label": "원문 편집",
          title: "원문 편집",
          disabled: this.state.applyState === "Applying",
          onClick: () => this.open(),
        },
        e("span", null, "원문 편집"),
      ),
      this.state.open
        ? e(ReactDocumentSourceEditorDialog, {
            body: this.state.draft,
            applyState: this.state.applyState,
            onChange: (draft) => { if (!this.#applying) this.setState({ draft }); },
            onApply: this.#applyDraft,
            onCancel: this.#cancel,
          })
        : null,
    );
  }
}

export interface ReactDocumentSourceEditorDialogProps {
  /** Complete Markdown draft; this component never persists or normalizes it. */
  readonly body: string;
  /** Reports local CodeMirror edits to the owning draft controller. */
  readonly onChange: (body: string) => void;
  /** Invoked only by the explicit apply action. */
  readonly onApply: () => void;
  /** Discards the draft on cancel or Escape. */
  readonly onCancel: () => void;
  readonly applyState?: SourceApplyState;
}

/** Desktop presentation-only CodeMirror dialog over an isolated Markdown draft. */
export function ReactDocumentSourceEditorDialog({
  body,
  onChange,
  onApply,
  onCancel,
  applyState = "Idle",
}: ReactDocumentSourceEditorDialogProps): React.ReactElement {
  const e = React.createElement;
  const editorHost = React.useRef<HTMLDivElement | null>(null);
  const editorRef = React.useRef<CodeMirrorDocumentEditor | null>(null);
  const applyStateRef = React.useRef(applyState);
  applyStateRef.current = applyState;
  const onChangeRef = React.useRef(onChange);
  onChangeRef.current = onChange;

  React.useEffect(() => {
    if (!editorHost.current) return;
    const editor = mountCodeMirrorDocumentEditor({
      parent: editorHost.current,
      body,
      onChange(nextBody) {
        if (applyStateRef.current !== "Applying") onChangeRef.current(nextBody);
      },
    });
    editorRef.current = editor;
    editor.setReadOnly(applyStateRef.current === "Applying");
    editor.focus();
    return () => { editorRef.current = null; editor.destroy(); };
  }, []);

  React.useLayoutEffect(() => {
    editorRef.current?.setReadOnly(applyState === "Applying");
  }, [applyState]);

  return e(
    "div",
    {
      className: "document-source-dialog-backdrop",
      role: "presentation",
    },
    e(
      "section",
      {
        className: "document-source-dialog",
        role: "dialog",
        "aria-modal": true,
        "aria-labelledby": "document-source-dialog-title",
        "aria-busy": applyState === "Applying",
        onKeyDown: (event: React.KeyboardEvent<HTMLElement>) => {
          if (applyState === "Applying" && (event.key === "Escape" || ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "s"))) {
            event.preventDefault();
            event.stopPropagation();
            return;
          }
          handleModalKeyboard(event, onCancel);
        },
      },
      e(
        "header",
        { className: "document-source-dialog-heading" },
        e("h2", { id: "document-source-dialog-title" }, "Markdown 원문 편집"),
        e("p", null, "적용하기 전까지 현재 문서는 변경되지 않습니다."),
      ),
      e("div", {
        ref: editorHost,
        className: "document-source-code-editor",
        "data-codemirror-host": "mounted",
        role: "group",
        "aria-label": "Markdown 원문 편집기",
      }),
      e(
        "footer",
        { className: "document-source-dialog-actions" },
        applyState === "Applying" ? e("span", { className: "document-source-apply-status", role: "status", "aria-live": "polite" }, "원문을 적용하고 있습니다…") : null,
        applyState === "Failed" ? e("span", { className: "document-source-apply-status", role: "alert" }, "원문 적용을 완료하지 못했습니다. 초안을 유지했으니 다시 시도해 주세요.") : null,
        e("button", { type: "button", "data-action": "cancel-markdown-source", onClick: onCancel, disabled: applyState === "Applying" }, "취소"),
        e("button", { type: "button", className: "primary-action", "data-action": "apply-markdown-source", onClick: onApply, disabled: applyState === "Applying" }, applyState === "Applying" ? "적용 중…" : applyState === "Failed" ? "다시 적용" : "적용"),
      ),
    ),
  );
}

function afterSourceApplyPaint(ownerWindow: Window | null | undefined, apply: () => void): () => void {
  if (!ownerWindow?.requestAnimationFrame) {
    const timer = setTimeout(apply, 0);
    return () => clearTimeout(timer);
  }
  let first: number | undefined;
  let second: number | undefined;
  first = ownerWindow.requestAnimationFrame(() => {
    first = undefined;
    second = ownerWindow.requestAnimationFrame(() => {
      second = undefined;
      apply();
    });
  });
  return () => {
    if (first !== undefined) ownerWindow.cancelAnimationFrame(first);
    if (second !== undefined) ownerWindow.cancelAnimationFrame(second);
  };
}
