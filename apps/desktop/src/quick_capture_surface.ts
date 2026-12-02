import React, { useEffect, useRef, useState } from "react";

import type { TauriInvoke } from "./tauri_home_transport.ts";

type QuickCaptureSource = "global_shortcut" | "status_bar";
type QuickCaptureResponse = { ok: boolean; errorCode?: string; retryable: boolean };
type QuickCaptureDraftPrivateResponse = { present: boolean; text?: string; retryable: boolean };
type CaptureSurfaceState = "idle" | "saving" | "dismissing" | "saved" | "dismiss_failed" | "error";

export function QuickCaptureSurface({ invoke }: { invoke?: TauriInvoke }) {
  const [text, setText] = useState("");
  const [status, setStatus] = useState<CaptureSurfaceState>("idle");
  const [message, setMessage] = useState("");
  const statusRef = useRef<CaptureSurfaceState>("idle");
  const editorRef = useRef<HTMLTextAreaElement>(null);
  const changeStatus = (next: CaptureSurfaceState) => { statusRef.current = next; setStatus(next); };
  const isBusy = () => statusRef.current === "saving" || statusRef.current === "dismissing";
  const inputRevision = useRef(0);
  const composition = useRef<"Idle" | "Composing">("Idle");
  const saveDraft = async (value: string) => {
    if (!invoke || !value.trim()) return;
    await invoke("save_desktop_quick_capture_draft", {
      request: { text: value, source: "global_shortcut" satisfies QuickCaptureSource },
    });
  };
  useEffect(() => {
    if (!invoke) return;
    const revision = inputRevision.current;
    let lifecycle: "Mounted" | "Disposed" = "Mounted";
    void invoke("load_desktop_quick_capture_draft")
      .then((value) => value as QuickCaptureDraftPrivateResponse)
      .then((draft) => {
        if (lifecycle === "Mounted" && revision === inputRevision.current && draft.present && typeof draft.text === "string" && draft.text) {
          setText(draft.text);
          changeStatus("idle");
          setMessage("저장하지 못한 입력을 복구했습니다.");
        }
      })
      .catch(() => undefined);
    return () => { lifecycle = "Disposed"; };
  }, [invoke]);
  useEffect(() => {
    const focusEditor = () => {
      if (isBusy()) return;
      if (statusRef.current === "saved") { changeStatus("idle"); setMessage(""); }
      editorRef.current?.focus();
    };
    window.addEventListener("focus", focusEditor);
    return () => window.removeEventListener("focus", focusEditor);
  }, []);
  const discard = async () => {
    if (!invoke || isBusy()) return;
    const revision = ++inputRevision.current;
    try {
      const response = await invoke("discard_desktop_quick_capture_draft") as QuickCaptureResponse;
      if (revision !== inputRevision.current) return;
      if (!response.ok) throw new Error("unavailable");
      setText(""); changeStatus("idle"); setMessage("복구한 입력을 폐기했습니다.");
    } catch { if (revision === inputRevision.current) setMessage("입력을 폐기하지 못했습니다. 다시 시도해 주세요."); }
  };
  const openSavedDocument = async () => {
    if (!invoke || !["saved", "dismiss_failed"].includes(statusRef.current)) return;
    const revision = inputRevision.current;
    try {
      const response = await invoke("open_desktop_quick_capture_document") as QuickCaptureResponse;
      if (!response.ok) throw new Error("unavailable");
    } catch { if (revision === inputRevision.current) setMessage("저장한 문서를 열지 못했습니다."); }
  };
  const dismissSaved = async () => {
    changeStatus("dismissing"); setMessage("저장했습니다. 창을 닫는 중입니다.");
    try {
      const response = await invoke!("dismiss_desktop_quick_capture_window") as QuickCaptureResponse;
      if (!response.ok) throw new Error("unavailable");
      changeStatus("saved"); setMessage("저장했습니다.");
    } catch {
      changeStatus("dismiss_failed"); setMessage("저장은 완료했습니다. 창을 숨기지 못했습니다. 창 닫기를 다시 시도해 주세요.");
    }
  };
  const submit = async () => {
    if (!["idle", "error"].includes(statusRef.current) || composition.current === "Composing") return;
    if (!text.trim()) { changeStatus("error"); setMessage("내용을 입력해 주세요."); return; }
    if (!invoke) { changeStatus("error"); setMessage("저장 기능을 사용할 수 없습니다."); return; }
    inputRevision.current += 1;
    changeStatus("saving"); setMessage("");
    try {
      const response = await invoke("execute_desktop_quick_capture", { request: { text, source: "global_shortcut" satisfies QuickCaptureSource } }) as QuickCaptureResponse;
      if (response.ok) { setText(""); await dismissSaved(); return; }
      changeStatus("error");
      setMessage(response.errorCode === "QUICK_CAPTURE_RECOVERY_REQUIRED" ? "저장을 확인 중입니다. 다시 시도해 주세요." : "저장하지 못했습니다. 다시 시도해 주세요.");
    } catch { changeStatus("error"); setMessage("저장하지 못했습니다. 다시 시도해 주세요."); }
  };
  const byteLength = new TextEncoder().encode(text).length;
  return React.createElement("main", { className: "quick-capture-surface", "data-quick-capture-state": status,
    "data-quick-capture-window-state": status === "saved" ? "hidden" : "visible" },
    React.createElement("section", { className: "quick-capture-card", "aria-labelledby": "quick-capture-title" },
      React.createElement("header", { className: "quick-capture-header" },
        React.createElement("span", { className: "quick-capture-eyebrow" }, "INBOX"),
        React.createElement("h1", { id: "quick-capture-title" }, "빠른 입력"),
        React.createElement("p", null, "생각이 사라지기 전에 남겨 두세요. 저장하면 Inbox에서 정리할 수 있습니다."),
      ),
      React.createElement("div", { className: "quick-capture-editor" },
        React.createElement("label", { htmlFor: "quick-capture-text" }, "내용"),
        React.createElement("textarea", {
          id: "quick-capture-text",
          ref: editorRef,
          value: text,
          onChange: (event: React.ChangeEvent<HTMLTextAreaElement>) => {
            const value = event.target.value;
            inputRevision.current += 1;
            setText(value);
            changeStatus("idle");
            setMessage("");
            void saveDraft(value).catch(() => undefined);
          },
          onKeyDown: (event: React.KeyboardEvent<HTMLTextAreaElement>) => {
            if ((event.metaKey || event.ctrlKey) && event.key === "Enter") {
              if (composition.current === "Composing" || event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;
              event.preventDefault();
              void submit();
            }
          },
          onCompositionStart: () => { composition.current = "Composing"; },
          onCompositionEnd: () => { composition.current = "Idle"; },
          placeholder: "무슨 생각이 떠올랐나요?",
          disabled: status === "saving" || status === "dismissing",
          autoFocus: true,
          "aria-label": "빠른 입력 내용",
          "aria-keyshortcuts": "Meta+Enter Control+Enter",
        }),
        React.createElement("div", { className: "quick-capture-editor-meta" },
          React.createElement("span", null, "Markdown으로 저장됩니다"),
          React.createElement("span", null, `${Math.ceil(byteLength / 1024)} / 64 KB`),
        ),
      ),
      message ? React.createElement("p", { className: `quick-capture-message is-${status}`, role: "status", "aria-live": "polite" }, message) : null,
      React.createElement("footer", { className: "quick-capture-actions" },
        React.createElement("span", { className: "quick-capture-shortcut" }, "⌘↵로 바로 저장"),
        React.createElement("div", { className: "quick-capture-action-buttons" },
          text ? React.createElement("button", { className: "quick-capture-discard", type: "button", onClick: () => void discard(), disabled: status === "saving" || status === "dismissing" }, "입력 폐기") : null,
          status === "saved" || status === "dismiss_failed" ? React.createElement("button", { className: "quick-capture-open", type: "button", onClick: () => void openSavedDocument() }, "문서 열기") : null,
          status === "dismiss_failed" ? React.createElement("button", { type: "button", "data-action": "retry-quick-capture-dismiss",
            onClick: () => { if (statusRef.current === "dismiss_failed") void dismissSaved(); } }, "창 닫기 다시 시도") : null,
          React.createElement("button", { className: "quick-capture-submit", type: "button", onClick: () => void submit(), disabled: status === "saving" || status === "dismissing" || status === "saved" || status === "dismiss_failed" }, status === "saving" ? "저장 중…" : "Inbox에 저장"),
        ),
      ),
    ),
  );
}
