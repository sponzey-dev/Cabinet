import React from "react";
export type CaptureRefreshNoticeState = "Ready" | "Refreshing" | "Failed" | "Unavailable";
export function ReactCaptureRefreshNotice({ state, onRetry }: { state: CaptureRefreshNoticeState; onRetry: () => void }): React.ReactElement | null {
  if (state === "Ready") return null;
  const refreshing = state === "Refreshing";
  return React.createElement("section", { className: "capture-refresh-notice", role: refreshing ? "status" : "alert" },
    React.createElement("p", { className: refreshing ? "state-text" : "state-text failed" }, refreshing
      ? "새 기록의 정보를 확인하고 있습니다."
      : state === "Unavailable" ? "새 기록의 화면 갱신을 확인하지 못했습니다." : "새 기록의 검색·관계 반영을 확인하지 못했습니다."),
    React.createElement("button", { type: "button", "data-action": "retry-capture-refresh", onClick: onRetry, disabled: refreshing }, refreshing ? "확인 중…" : "다시 확인"),
  );
}
