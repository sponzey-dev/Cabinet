export interface LocalRestConnection { readonly state: string; readonly endpoint?: string; readonly error?: string; readonly token?: string; }
export interface LocalRestSettingsState extends LocalRestConnection { readonly token?: string; readonly copyStatus?: "copied" | "failed"; }
export type LocalRestResultSource = "enable" | "rotate" | "status" | "disable";

export function createLocalRestSettingsState(): LocalRestSettingsState {
  return { state: "disabled" };
}

export function applyLocalRestConnection(
  _: LocalRestSettingsState,
  connection: LocalRestConnection,
  source: LocalRestResultSource,
): LocalRestSettingsState {
  return {
    state: connection.state,
    ...(connection.endpoint === undefined ? {} : { endpoint: connection.endpoint }),
    ...(connection.error === undefined ? {} : { error: connection.error }),
    ...((source === "enable" || source === "rotate") && connection.token !== undefined
      ? { token: connection.token }
      : {}),
  };
}

export function clearLocalRestToken(state: LocalRestSettingsState): LocalRestSettingsState {
  const { token: _, copyStatus: __, ...withoutToken } = state;
  return withoutToken;
}

export function applyLocalRestCopyStatus(
  state: LocalRestSettingsState,
  copyStatus: "copied" | "failed",
): LocalRestSettingsState {
  return { ...state, copyStatus };
}
