import type { TauriEventListen } from "./tauri_asset_drop_transport.ts";

export const CAPTURE_SAVED_EVENT = "cabinet-quick-capture-saved";
export interface DesktopCaptureSaved {
  readonly workspaceId: string;
  readonly documentId: string;
  readonly projectionReady: boolean;
}
export async function subscribeDesktopCaptureSaved(
  listen: TauriEventListen,
  workspaceId: string,
  refresh: (notification: DesktopCaptureSaved) => Promise<void>,
  onError: (notification: DesktopCaptureSaved) => void,
): Promise<() => void> {
  let state: "Idle" | "Refreshing" | "Queued" | "Disposed" = "Idle";
  const isDisposed = () => state === "Disposed";
  let queued: DesktopCaptureSaved | undefined;
  const drain = async (first: DesktopCaptureSaved) => {
    let current = first;
    while (!isDisposed()) {
      try { await refresh(current); } catch { if (!isDisposed()) onError(current); }
      if (state === "Queued" && queued) {
        current = queued; queued = undefined; state = "Refreshing";
      } else {
        if (!isDisposed()) state = "Idle";
        return;
      }
    }
  };
  let unlisten: () => void;
  try {
    unlisten = await listen(CAPTURE_SAVED_EVENT, ({ payload }) => {
      if (state === "Disposed" || !isNotification(payload, workspaceId)) return;
      if (state === "Idle") { state = "Refreshing"; void drain(payload); }
      else { queued = payload; state = "Queued"; }
    });
  } catch { throw new Error("CAPTURE_SAVED_SUBSCRIPTION_UNAVAILABLE"); }
  return () => { if (isDisposed()) return; state = "Disposed"; queued = undefined; try { unlisten(); } catch { /* Local disposal still prevents further event consumption. */ } };
}

function isNotification(value: unknown, workspaceId: string): value is DesktopCaptureSaved {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const candidate = value as Record<string, unknown>;
  return Object.keys(candidate).every(key => ["workspaceId", "documentId", "projectionReady"].includes(key))
    && candidate.workspaceId === workspaceId && typeof candidate.documentId === "string"
    && candidate.documentId.trim().length > 0 && candidate.documentId.length <= 512
    && !/[\u0000-\u001f\u007f]/u.test(candidate.documentId) && typeof candidate.projectionReady === "boolean";
}
