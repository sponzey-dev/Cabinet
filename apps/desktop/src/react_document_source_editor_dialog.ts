import React from "react";

import type { EditorSourceRange } from "@sponzey-cabinet/editor";
import { mountCodeMirrorDocumentEditor } from "./codemirror_document_editor.ts";
import { handleModalKeyboard } from "./modal_keyboard_policy.ts";

export interface ReactDocumentSourceEditorControllerProps {
  /** Current canonical Markdown body used to start a fresh modal draft. */
  readonly body: string;
  /** Called once with the complete draft only after explicit apply. */
  readonly onApply: (body: string) => void;
}

interface ReactDocumentSourceEditorControllerState {
  readonly open: boolean;
  readonly draft: string;
}

export class ReactDocumentSourceEditorController extends React.Component<
  ReactDocumentSourceEditorControllerProps,
  ReactDocumentSourceEditorControllerState
> {
  readonly #action = React.createRef<HTMLButtonElement>();

  state: ReactDocumentSourceEditorControllerState = {
    open: false,
    draft: this.props.body,
  };

  /** Opens a fresh draft; source fallback ranges are accepted without exposing editor coordinates. */
  open(_range?: EditorSourceRange): void {
    this.setState({ open: true, draft: this.props.body });
  }

  componentDidUpdate(
    _previousProps: ReactDocumentSourceEditorControllerProps,
    previousState: ReactDocumentSourceEditorControllerState,
  ): void {
    if (previousState.open && !this.state.open) this.#action.current?.focus();
  }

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
          onClick: () => this.open(),
        },
        e("span", null, "원문 편집"),
      ),
      this.state.open
        ? e(ReactDocumentSourceEditorDialog, {
            body: this.state.draft,
            onChange: (draft) => this.setState({ draft }),
            onApply: () => {
              this.props.onApply(this.state.draft);
              this.setState({ open: false });
            },
            onCancel: () => this.setState({ open: false }),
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
}

/** Desktop presentation-only CodeMirror dialog over an isolated Markdown draft. */
export function ReactDocumentSourceEditorDialog({
  body,
  onChange,
  onApply,
  onCancel,
}: ReactDocumentSourceEditorDialogProps): React.ReactElement {
  const e = React.createElement;
  const editorHost = React.useRef<HTMLDivElement | null>(null);
  const onChangeRef = React.useRef(onChange);
  onChangeRef.current = onChange;

  React.useEffect(() => {
    if (!editorHost.current) return;
    const editor = mountCodeMirrorDocumentEditor({
      parent: editorHost.current,
      body,
      onChange(nextBody) {
        onChangeRef.current(nextBody);
      },
    });
    editor.focus();
    return () => editor.destroy();
  }, []);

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
        onKeyDown: (event: React.KeyboardEvent<HTMLElement>) => handleModalKeyboard(event, onCancel),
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
        e("button", { type: "button", "data-action": "cancel-markdown-source", onClick: onCancel }, "취소"),
        e("button", { type: "button", className: "primary-action", "data-action": "apply-markdown-source", onClick: onApply }, "적용"),
      ),
    ),
  );
}
