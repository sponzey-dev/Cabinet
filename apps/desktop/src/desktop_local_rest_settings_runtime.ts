import {
  disableDesktopLocalRest,
  enableDesktopLocalRest,
  getDesktopLocalRestStatus,
  rotateDesktopLocalRest,
} from "./tauri_local_rest_transport.ts";
import {
  applyLocalRestConnection,
  type LocalRestResultSource,
  type LocalRestSettingsState,
} from "./local_rest_settings_controller.ts";
import type { TauriInvoke } from "./tauri_home_transport.ts";

export type LocalRestSettingsAction = LocalRestResultSource;

/** Executes one explicit local-REST lifecycle intent and fails closed on an invalid IPC result. */
export async function executeLocalRestSettingsAction(
  state: LocalRestSettingsState,
  invoke: TauriInvoke,
  action: LocalRestSettingsAction,
): Promise<LocalRestSettingsState> {
  const connection = action === "enable"
    ? await enableDesktopLocalRest(invoke)
    : action === "rotate"
      ? await rotateDesktopLocalRest(invoke)
      : action === "disable"
        ? await disableDesktopLocalRest(invoke)
        : await getDesktopLocalRestStatus(invoke);
  return connection
    ? applyLocalRestConnection(state, connection, action)
    : { state: "failed", error: "connection_unavailable" };
}
