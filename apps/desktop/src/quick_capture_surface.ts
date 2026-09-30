import React, { useEffect, useRef, useState } from "react";

import type { TauriInvoke } from "./tauri_home_transport.ts";

type QuickCaptureSource = "global_shortcut" | "status_bar";
type QuickCaptureResponse = { ok: boolean; errorCode?: string; retryable: boolean };
type QuickCaptureDraftPrivateResponse = { present: boolean; text?: string; retryable: boolean };

export function QuickCaptureSurface({ invoke }: { invoke?: TauriInvoke }) {
  const [text, setText] = useState("");
  const [status, setStatus] = useState<"idle" | "saving" | "saved" | "error">("idle");
  const [message, setMessage] = useState("");
  const savingRef = useRef(false);
  const saveDraft = async (value: string) => {
    if (!invoke || !value.trim()) return;
    await invoke("save_desktop_quick_capture_draft", {
      request: { text: value, source: "global_shortcut" satisfies QuickCaptureSource },
    });
  };
  useEffect(() => {
    if (!invoke) return;
    void invoke("load_desktop_quick_capture_draft")
      .then((value) => value as QuickCaptureDraftPrivateResponse)
      .then((draft) => {
        if (draft.present && draft.text) {
          setText(draft.text);
          setMessage("저장하지 못한 입력을 복구했습니다.");
        }
      })
      .catch(() => undefined);
  }, [invoke]);
  const discard = async () => {
    if (!invoke || savingRef.current) return;
    const response = await invoke("discard_desktop_quick_capture_draft") as QuickCaptureResponse;
    if (response.ok) {
      setText("");
      setStatus("idle");
      setMessage("복구한 입력을 폐기했습니다.");
    }
  };
  const openSavedDocument = async () => {
    if (!invoke || status !== "saved") return;
    const response = await invoke("open_desktop_quick_capture_document") as QuickCaptureResponse;
    if (!response.ok) setMessage("저장한 문서를 열지 못했습니다.");
  };
  const submit = async () => {
    if (savingRef.current) return;
    if (!text.trim()) { setStatus("error"); setMessage("내용을 입력해 주세요."); return; }
    if (!invoke) { setStatus("error"); setMessage("저장 기능을 사용할 수 없습니다."); return; }
    savingRef.current = true;
    setStatus("saving"); setMessage("");
    try {
      const response = await invoke("execute_desktop_quick_capture", { request: { text, source: "global_shortcut" satisfies QuickCaptureSource } }) as QuickCaptureResponse;
      if (response.ok) { setText(""); setStatus("saved"); setMessage("저장했습니다."); return; }
      setStatus("error");
      setMessage(response.errorCode === "QUICK_CAPTURE_RECOVERY_REQUIRED" ? "저장을 확인 중입니다. 다시 시도해 주세요." : "저장하지 못했습니다. 다시 시도해 주세요.");
    } catch { setStatus("error"); setMessage("저장하지 못했습니다. 다시 시도해 주세요."); }
    finally { savingRef.current = false; }
  };
  const byteLength = new TextEncoder().encode(text).length;
  return React.createElement("main", { className: "quick-capture-surface" },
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
          value: text,
          onChange: (event: React.ChangeEvent<HTMLTextAreaElement>) => {
            const value = event.target.value;
            setText(value);
            void saveDraft(value).catch(() => undefined);
          },
          onKeyDown: (event: React.KeyboardEvent<HTMLTextAreaElement>) => {
            if ((event.metaKey || event.ctrlKey) && event.key === "Enter") {
              event.preventDefault();
              void submit();
            }
          },
          placeholder: "무슨 생각이 떠올랐나요?",
          disabled: status === "saving",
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
          text ? React.createElement("button", { className: "quick-capture-discard", type: "button", onClick: () => void discard(), disabled: status === "saving" }, "입력 폐기") : null,
          status === "saved" ? React.createElement("button", { className: "quick-capture-open", type: "button", onClick: () => void openSavedDocument() }, "문서 열기") : null,
          React.createElement("button", { className: "quick-capture-submit", type: "button", onClick: () => void submit(), disabled: status === "saving" }, status === "saving" ? "저장 중…" : "Inbox에 저장"),
        ),
      ),
    ),
  );
}
