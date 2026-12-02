export type DocumentEditorSurfaceKind = "wysiwyg" | "milkdown";

export type DocumentSourceSurfaceKind = "plain-text-markdown";

export type DocumentEditorSurfaceLifecycleState =
  | "Idle"
  | "Mounting"
  | "Ready"
  | "Updating"
  | "Failed"
  | "Destroyed";

export const DEFAULT_DOCUMENT_EDITOR_SURFACE_KIND: DocumentEditorSurfaceKind = "milkdown";
export const PLAIN_TEXT_MARKDOWN_SOURCE_SURFACE_KIND: DocumentSourceSurfaceKind = "plain-text-markdown";

export interface DocumentEditorSurfaceInput {
  readonly body: string;
  readonly documentId?: string;
  readonly revision: number;
  readonly readOnly: boolean;
}

export interface DocumentEditorSurfaceChange {
  readonly body: string;
  readonly source: DocumentEditorSurfaceKind | DocumentSourceSurfaceKind;
  readonly revision: number;
}

export interface DocumentEditorSurfaceAdapter {
  readonly surfaceKind: DocumentEditorSurfaceKind;
  readonly lifecycleState: DocumentEditorSurfaceLifecycleState;
  readonly applyMarkdownBody: (body: string, revision: number) => void;
  readonly focus: () => void;
  readonly destroy: () => void;
}

export interface PlainTextMarkdownSourceSurfaceInput {
  readonly body: string;
  readonly documentId?: string;
  readonly onMarkdownChange: (body: string) => void;
}
