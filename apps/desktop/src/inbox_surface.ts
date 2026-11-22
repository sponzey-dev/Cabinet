import React, { useEffect, useId, useRef, useState } from "react";
import type { TauriInvoke } from "./tauri_home_transport.ts";

type InboxItem = { completionToken: string; title: string; capturedAt: number; status: "pending" | "processed" };
type InboxPage = { items: InboxItem[]; nextCursor?: string };
type InboxState = InboxPage & { loading: boolean; error?: string };
type ItemAction = { kind: "Idle" } | { kind: "Opening" | "Completing"; token: string };
type Props = { invoke?: TauriInvoke; refreshRevision?: number; onOpenDocument?: (documentId: string) => void };

export function InboxSurface({ invoke, refreshRevision = 0, onOpenDocument }: Props) {
  const headingId = useId();
  const [state, setState] = useState<InboxState>({ loading: true, items: [] });
  const [action, setAction] = useState<ItemAction>({ kind: "Idle" });
  const [feedback, setFeedback] = useState<string>();
  const actionRef = useRef<ItemAction>({ kind: "Idle" });
  const requestGeneration = useRef(0);
  const lifecycle = useRef<"Mounted" | "Disposed">("Mounted");
  const isMounted = () => lifecycle.current === "Mounted";
  const load = async (cursor?: string) => {
    if (!isMounted()) return;
    const generation = ++requestGeneration.current;
    setState((current) => ({ ...current, loading: true, error: undefined }));
    try {
      if (!invoke) throw new Error("unavailable");
      const result = readPage(await invoke("get_desktop_inbox", { request: { cursor, status: "pending", limit: 20 } }));
      if (!isMounted() || generation !== requestGeneration.current) return;
      if (!result || (cursor && result.nextCursor === cursor)) throw new Error("invalid page");
      setState(current => {
        const existing = cursor ? current.items : [];
        const tokens = new Set(existing.map(item => item.completionToken));
        return { loading: false, items: [...existing, ...result.items.filter(item => !tokens.has(item.completionToken))], nextCursor: result.nextCursor };
      });
    } catch {
      if (isMounted() && generation === requestGeneration.current) {
        setState(current => ({ ...current, loading: false, error: "Inbox를 불러올 수 없습니다." }));
      }
    }
  };
  useEffect(() => {
    lifecycle.current = "Mounted";
    void load();
    return () => { lifecycle.current = "Disposed"; requestGeneration.current += 1; };
  }, [invoke, refreshRevision]);
  const perform = async (kind: "Opening" | "Completing", token: string) => {
    if (!invoke || !isMounted() || actionRef.current.kind !== "Idle" || state.loading) return;
    if (kind === "Opening" && !onOpenDocument) return;
    const operation: ItemAction = { kind, token }; const generation = requestGeneration.current;
    actionRef.current = operation; setAction(operation); setFeedback(undefined);
    try {
      const response = await invoke(kind === "Opening" ? "resolve_desktop_inbox_document" : "complete_desktop_inbox_item", { request: { completionToken: token } });
      if (!isMounted() || generation !== requestGeneration.current) return;
      const result = record(response);
      if (!result || result.ok !== true) throw new Error("unavailable");
      if (kind === "Opening") {
        if (typeof result.documentId !== "string" || !result.documentId.trim()) throw new Error("invalid document");
        onOpenDocument?.(result.documentId);
      } else { await load(); }
    } catch {
      if (isMounted() && generation === requestGeneration.current) {
        setFeedback(kind === "Opening" ? "문서를 열지 못했습니다. 목록을 새로고침한 뒤 다시 시도하세요." : "완료 처리하지 못했습니다. 다시 시도하세요.");
      }
    } finally {
      if (actionRef.current === operation) {
        actionRef.current = { kind: "Idle" };
        if (isMounted()) setAction({ kind: "Idle" });
      }
    }
  };
  const e = React.createElement;
  const busy = state.loading || action.kind !== "Idle";
  return e("section", { className: "inbox-summary", "aria-labelledby": headingId },
    e("h2", { id: headingId }, "Inbox"),
    state.loading ? e("p", { role: "status" }, "Inbox를 불러오는 중입니다") : null,
    state.error ? e("p", { role: "status" }, state.error) : null,
    feedback ? e("p", { role: "status" }, feedback) : null,
    action.kind !== "Idle" ? e("p", { role: "status" }, action.kind === "Opening" ? "문서를 여는 중입니다" : "완료 처리 중입니다") : null,
    !state.loading && !state.error && state.items.length === 0
      ? e("p", null, state.nextCursor ? "다음 항목을 확인할 수 있습니다." : "새 Inbox 항목이 없습니다.") : null,
    state.items.length ? e("ul", null, state.items.map(item => e("li", { key: item.completionToken },
      e("button", { type: "button", className: "inbox-document-title", "data-action": "open-inbox-document", disabled: busy || !onOpenDocument,
        onClick: () => void perform("Opening", item.completionToken) }, item.title),
      e("div", { className: "inbox-item-actions" }, e("span", null, item.status === "pending" ? "처리 전" : "처리됨"),
        item.status === "pending" ? e("button", { type: "button", "data-action": "complete-inbox-item", disabled: busy,
          onClick: () => void perform("Completing", item.completionToken) }, "완료") : null),
    ))) : null,
    state.nextCursor ? e("button", { type: "button", "data-action": "load-more-inbox", disabled: busy,
      onClick: () => void load(state.nextCursor) }, "더 보기") : null,
    state.error || feedback ? e("button", { type: "button", "data-action": "retry-inbox", disabled: busy,
      onClick: () => { setFeedback(undefined); void load(); } }, "다시 시도") : null,
  );
}

function record(value: unknown): Record<string, unknown> | undefined {
  return value !== null && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : undefined;
}
function readPage(value: unknown): InboxPage | undefined {
  const page = record(value);
  if (!page || page.ok !== true || !Array.isArray(page.items) || page.items.length > 20) return undefined;
  if (page.nextCursor != null && (typeof page.nextCursor !== "string" || !page.nextCursor)) return undefined;
  const items: InboxItem[] = []; const tokens = new Set<string>();
  for (const value of page.items) {
    const item = record(value);
    if (!item || typeof item.completionToken !== "string" || !item.completionToken || tokens.has(item.completionToken)
      || typeof item.title !== "string" || !item.title.trim() || typeof item.capturedAt !== "number" || !Number.isSafeInteger(item.capturedAt)
      || (item.status !== "pending" && item.status !== "processed")) return undefined;
    tokens.add(item.completionToken);
    items.push({ completionToken: item.completionToken, title: item.title, capturedAt: item.capturedAt, status: item.status });
  }
  return { items, nextCursor: (page.nextCursor as string | undefined) ?? undefined };
}
