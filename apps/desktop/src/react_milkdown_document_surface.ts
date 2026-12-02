import React from "react";

import type {
  MilkdownDocumentSurfaceAdapter,
} from "./milkdown_document_surface.ts";
export interface ReactMilkdownDocumentSurfaceProps {
  readonly adapter: MilkdownDocumentSurfaceAdapter;
  readonly readOnly: boolean;
  readonly body?: string;
  readonly revision?: number;
  readonly presentationKey?: string;
}

export function ReactMilkdownDocumentSurface({
  adapter,
  readOnly,
  body,
  revision,
  presentationKey,
}: ReactMilkdownDocumentSurfaceProps): React.ReactElement {
  const e = React.createElement;

  return e(
    "section",
    {
      className: "milkdown-document-surface",
      "data-editor-surface": adapter.surfaceKind,
      "data-editor-runtime": adapter.editorRuntimeKind ?? "milkdown-core",
      "data-editor-lifecycle": adapter.lifecycleState,
      "data-editor-revision": String(adapter.currentRevision),
      "aria-label": "문서 편집",
      "aria-readonly": readOnly,
    },
    adapter.lastExportStatus === "Failed" ? renderExportFailure(e, adapter) : null,
    e(MilkdownRuntimeHost, { adapter, body, revision, presentationKey }),
    adapter.cabinetSyntaxPresentation.fallbacks.map((fallback, index) => e(
      "div",
      {
        key: `${fallback.reason}-${fallback.sourceRange.start}-${index}`,
        className: "milkdown-source-fallback",
        "data-cabinet-fallback-reason": fallback.reason,
      },
      e("span", null, sourceFallbackLabel(fallback.reason)),
      e(
        "button",
        {
          type: "button",
          className: "text-action",
          "data-action": "edit-unsupported-markdown-source",
          "aria-label": "원문에서 편집",
          onClick: () => adapter.handleCabinetSyntaxAction({ action: "OpenSourceEditor", fallback }),
        },
        "원문에서 편집",
      ),
    )),
  );
}

function sourceFallbackLabel(reason: string): string {
  switch (reason) {
    case "callout":
      return "지원되지 않는 콜아웃";
    case "blockquote":
      return "Markdown 인용 블록";
    case "code_block":
      return "Markdown 코드 블록";
    case "raw_html":
      return "지원되지 않는 HTML 블록";
    default:
      return "지원되지 않는 Markdown 블록";
  }
}

function renderExportFailure(
  e: typeof React.createElement,
  adapter: MilkdownDocumentSurfaceAdapter,
): React.ReactElement {
  return e(
    "div",
    {
      className: "milkdown-export-recovery",
      role: "alert",
      "data-editor-export-status": "failed",
    },
    e("strong", null, "문서 원문을 안전하게 내보내지 못했습니다"),
    e("span", null, "현재 화면을 새로고침한 뒤 다시 저장해 주세요."),
  );
}

class MilkdownRuntimeHost extends React.Component<{
  readonly adapter: MilkdownDocumentSurfaceAdapter;
  readonly body?: string;
  readonly revision?: number;
  readonly presentationKey?: string;
}> {
  private root: HTMLDivElement | null = null;
  private disposed = false;

  componentDidMount(): void {
    this.applyExternalBody(this.props);
    this.mountAdapter(this.props.adapter);
  }

  componentDidUpdate(previousProps: { readonly adapter: MilkdownDocumentSurfaceAdapter; readonly body?: string; readonly revision?: number; readonly presentationKey?: string }): void {
    if (previousProps.adapter === this.props.adapter) {
      if (
        previousProps.body !== this.props.body
        || previousProps.revision !== this.props.revision
        || previousProps.presentationKey !== this.props.presentationKey
      ) {
        this.applyExternalBody(this.props);
      }
      return;
    }
    void previousProps.adapter.destroy();
    this.applyExternalBody(this.props);
    this.mountAdapter(this.props.adapter);
  }

  componentWillUnmount(): void {
    this.disposed = true;
    void this.props.adapter.destroy();
    this.root?.replaceChildren();
  }

  render(): React.ReactElement {
    return React.createElement("div", {
      ref: (root: HTMLDivElement | null) => {
        this.root = root;
      },
      className: "milkdown-editor-host",
      "data-milkdown-host": "runtime-mount",
    });
  }

  private mountAdapter(adapter: MilkdownDocumentSurfaceAdapter): void {
    if (!this.root) return;
    this.root.replaceChildren();
    void adapter.mount(this.root).then(() => {
      if (this.disposed) void adapter.destroy();
    });
  }

  private applyExternalBody(props: {
    readonly adapter: MilkdownDocumentSurfaceAdapter;
    readonly body?: string;
    readonly revision?: number;
    readonly presentationKey?: string;
  }): void {
    if (props.body === undefined || props.revision === undefined) return;
    props.adapter.applyMarkdownBody(props.body, props.revision);
  }
}
