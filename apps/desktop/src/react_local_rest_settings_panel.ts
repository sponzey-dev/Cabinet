import React, { useState } from "react";
import type { DesktopLocalRestConnection } from "./tauri_local_rest_transport.ts";
import type { LocalRestSettingsState } from "./local_rest_settings_controller.ts";

const e = React.createElement;

export interface LocalRestSettingsPanelProps {
  readonly state: LocalRestSettingsState;
  readonly onEnable: () => void;
  readonly onRotate: () => void;
  readonly onDisable: () => void;
  readonly onClearToken: () => void;
  readonly onCopyEndpoint: () => void;
  readonly onCopyToken: () => void;
}

/** Presentation-only local REST connection controls; the token is never copied or persisted here. */
export function ReactLocalRestSettingsPanel(props: LocalRestSettingsPanelProps) {
  const running = props.state.state === "running";
  return e("section", { className: "local-rest-settings", "aria-label": "로컬 REST 연결" },
    e("h2", null, "로컬 REST 연결"),
    e("p", null, running ? "이 기기에서만 연결을 허용합니다." : "연결이 꺼져 있습니다."),
    props.state.endpoint ? e("div", { className: "local-rest-endpoint" },
      e("output", { "data-local-rest-endpoint": true }, props.state.endpoint),
      e("button", { type: "button", "data-action": "copy-local-rest-endpoint", onClick: props.onCopyEndpoint }, "주소 복사"),
    ) : null,
    props.state.error ? e("p", { role: "status" }, "연결 상태를 확인할 수 없습니다.") : null,
    props.state.copyStatus === "copied" ? e("p", { role: "status" }, "클립보드에 복사했습니다.") : null,
    props.state.copyStatus === "failed" ? e("p", { role: "status" }, "복사하지 못했습니다.") : null,
    props.state.token ? e("div", { className: "local-rest-token" },
      e("p", null, "이 토큰은 지금 한 번만 표시됩니다."),
      e("code", { "data-local-rest-token": true }, props.state.token),
      e("button", { type: "button", "data-action": "copy-local-rest-token", onClick: props.onCopyToken }, "토큰 복사"),
      e("button", { type: "button", "data-action": "clear-local-rest-token", onClick: props.onClearToken }, "숨기기"),
    ) : null,
    running
      ? e("div", null,
        e("button", { type: "button", "data-action": "rotate-local-rest-token", onClick: props.onRotate }, "토큰 교체"),
        e("button", { type: "button", "data-action": "disable-local-rest", onClick: props.onDisable }, "연결 끄기"),
      )
      : e("button", { type: "button", "data-action": "enable-local-rest", onClick: props.onEnable }, "연결 켜기"),
  );
}
