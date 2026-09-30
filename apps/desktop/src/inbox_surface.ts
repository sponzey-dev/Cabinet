import React, { useEffect, useState } from "react";
import type { TauriInvoke } from "./tauri_home_transport.ts";

type InboxItem = { completionToken: string; capturedAt: number; status: "pending" | "processed" };
type InboxResponse = { ok: boolean; items: InboxItem[]; nextCursor?: string; errorCode?: string; retryable: boolean };

export function InboxSurface({ invoke }: { invoke?: TauriInvoke }) {
  const [state, setState] = useState<{ loading: boolean; items: InboxItem[]; nextCursor?: string; error?: string }>({ loading: true, items: [] });
  const load = async (cursor?: string) => {
    if (!invoke) { setState({ loading: false, items: [], error: "Inbox를 불러올 수 없습니다." }); return; }
    setState((current) => ({ ...current, loading: true, error: undefined }));
    try {
      const response = await invoke("get_desktop_inbox", { request: { cursor, status: "pending", limit: 20 } }) as InboxResponse;
      setState(response.ok ? (current) => ({ loading: false, items: cursor ? [...current.items, ...response.items] : response.items, nextCursor: response.nextCursor }) : { loading: false, items: [], error: "Inbox를 불러올 수 없습니다." });
    } catch { setState({ loading: false, items: [], error: "Inbox를 불러올 수 없습니다." }); }
  };
  useEffect(() => { void load(); }, []);
  const e = React.createElement;
  const complete = async (completionToken: string) => { if (invoke) { await invoke("complete_desktop_inbox_item", { request: { completionToken } }); await load(); } };
  return e("section", { className: "inbox-summary", "aria-labelledby": "inbox-title" },
    e("h2", { id: "inbox-title" }, "Inbox"),
    state.loading ? e("p", { "aria-live": "polite" }, "Inbox를 불러오는 중입니다")
      : state.error ? e("button", { type: "button", onClick: () => void load() }, "다시 시도")
      : state.items.length === 0 ? e("p", null, "새 Inbox 항목이 없습니다.")
      : e(React.Fragment, null,
        e("ul", null, state.items.map((item, index) => e("li", { key: `${item.capturedAt}-${index}` }, item.status === "pending" ? e(React.Fragment, null, "처리 전", e("button", { type: "button", onClick: () => void complete(item.completionToken) }, "완료")) : "처리됨"))),
        state.nextCursor ? e("button", { type: "button", onClick: () => void load(state.nextCursor) }, "더 보기") : null,
      ),
  );
}
