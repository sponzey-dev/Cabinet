import React from "react";
import type { DesktopAssetSurfaceSnapshot } from "./desktop_asset_controller.ts";
import { isOriginalDeletionContextCurrent } from "./desktop_asset_original_deletion_controller.ts";
import { handleModalKeyboard } from "./modal_keyboard_policy.ts";
export function ReactAssetOriginalDeletionDialog({ snapshot, onConfirm, onCancel, onPreview }: {
  readonly snapshot: DesktopAssetSurfaceSnapshot;
  readonly onConfirm?: () => void;
  readonly onCancel?: () => void;
  readonly onPreview?: () => void;
}): React.ReactElement | null {
  const view = snapshot.originalDeletion;
  const open = Boolean(view && view.phase !== "Completed" && isOriginalDeletionContextCurrent(snapshot));
  const dialog = React.useRef<HTMLDivElement>(null);
  React.useEffect(() => {
    if (!open || typeof document === "undefined") return undefined;
    const previous = document.activeElement as HTMLElement | null;
    const first = dialog.current?.querySelector<HTMLButtonElement>("button:not([disabled])");
    (first ?? dialog.current)?.focus();
    return () => {
      const target = previous?.isConnected ? previous : document.querySelector<HTMLElement>("[data-action='search-assets']");
      target?.focus();
    };
  }, [open]);
  if (!open || !view) return null;
  const pending = view.phase === "Applying";
  const locked = pending || view.phase === "RecoveryRequired";
  const canConfirm = Boolean(view.preview?.canDelete && (view.phase === "PreviewReady"
    || (view.retryable && view.command && ["Failed", "Busy", "RecoveryRequired"].includes(view.phase))));
  const fileName = view.preview?.fileName ?? snapshot.page?.assets.find(a => a.assetId === view.context.assetId)?.fileName ?? "선택한 파일";
  const message = view.phase === "Previewing" ? "삭제 가능 여부를 확인하고 있습니다."
    : view.phase === "BlockedReferenced" ? "문서 또는 Canvas에서 사용 중인 파일은 원본을 삭제할 수 없습니다."
    : view.phase === "Conflict" ? "파일이 변경되었습니다. 삭제 가능 여부를 다시 확인하세요."
    : view.phase === "RecoveryRequired" ? "삭제 작업의 마무리가 필요합니다. 같은 요청으로 다시 시도하세요."
    : view.phase === "Busy" ? "다른 작업이 사용 중입니다. 잠시 후 다시 시도하세요."
    : view.phase === "Failed" || view.phase === "NotFound" ? "파일을 확인하거나 삭제하지 못했습니다. 다시 확인하세요."
    : pending ? "삭제 중입니다." : "삭제하면 과거 문서의 첨부 복원에 이 원본을 사용할 수 없습니다.";
  const e = React.createElement;
  const dismiss = () => { if (!locked) onCancel?.(); };
  return e("div", { className: "document-delete-dialog-backdrop" }, e("div", {
    className: "document-delete-dialog", ref: dialog, role: "dialog", "aria-modal": true, tabIndex: -1,
    "aria-labelledby": "original-delete-dialog-title", "aria-describedby": "original-delete-dialog-description",
    onKeyDown: (event: React.KeyboardEvent<HTMLDivElement>) => {
      if (event.key === "Tab" && !event.currentTarget.querySelector("button:not([disabled])")) {
        event.preventDefault(); event.currentTarget.focus(); return;
      }
      handleModalKeyboard(event, dismiss);
    },
  }, e("h2", { id: "original-delete-dialog-title" }, "첨부 원본을 삭제할까요?"),
  e("p", null, e("strong", null, fileName)),
  e("p", { id: "original-delete-dialog-description" }, "문서 이력과 기존 백업은 유지됩니다. 원본 삭제와 문서 연결 해제는 다른 작업입니다."),
  e("p", { "aria-live": "polite", role: "status" }, message),
  e("div", { className: "document-delete-dialog-actions" },
    e("button", { type: "button", "data-action": "cancel-original-asset-delete", disabled: locked || !onCancel, onClick: dismiss }, "취소"),
    ["Conflict", "BlockedReferenced", "NotFound", "Failed", "Busy"].includes(view.phase) && !view.command
      || view.phase === "Conflict" || view.phase === "BlockedReferenced"
      ? e("button", { type: "button", "data-action": "refresh-original-asset-delete", disabled: !onPreview, onClick: onPreview }, "다시 확인") : null,
    e("button", { type: "button", className: "danger-action", "data-action": "confirm-original-asset-delete",
      disabled: !canConfirm || !onConfirm, onClick: onConfirm }, pending ? "삭제 중" : view.command ? "같은 요청으로 다시 시도" : "원본 삭제"),
  )));
}
