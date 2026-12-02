import type { TauriInvoke } from "./tauri_home_transport.ts";

export type DesktopLocalRestState = "disabled" | "running" | "failed" | "recovery_required" | "transitioning";

export interface DesktopLocalRestConnection {
  readonly state: DesktopLocalRestState;
  readonly endpoint?: string;
  readonly error?: string;
  /** Present only for the immediate explicit enable/rotate response. */
  readonly token?: string;
}

export function enableDesktopLocalRest(invoke: TauriInvoke): Promise<DesktopLocalRestConnection | undefined> {
  return invokeConnection(invoke, "enable_desktop_local_rest", true);
}

export function rotateDesktopLocalRest(invoke: TauriInvoke): Promise<DesktopLocalRestConnection | undefined> {
  return invokeConnection(invoke, "rotate_desktop_local_rest", true);
}

export function disableDesktopLocalRest(invoke: TauriInvoke): Promise<DesktopLocalRestConnection | undefined> {
  return invokeConnection(invoke, "disable_desktop_local_rest", false);
}

export function getDesktopLocalRestStatus(invoke: TauriInvoke): Promise<DesktopLocalRestConnection | undefined> {
  return invokeConnection(invoke, "desktop_local_rest_status", false);
}

async function invokeConnection(
  invoke: TauriInvoke,
  command: "enable_desktop_local_rest" | "rotate_desktop_local_rest" | "disable_desktop_local_rest" | "desktop_local_rest_status",
  allowsToken: boolean,
): Promise<DesktopLocalRestConnection | undefined> {
  try {
    const response = await invoke(command);
    return isConnection(response, allowsToken) ? response : undefined;
  } catch {
    return undefined;
  }
}

function isConnection(value: unknown, allowsToken: boolean): value is DesktopLocalRestConnection {
  if (!isRecord(value)) return false;
  const allowed = allowsToken ? ["state", "endpoint", "error", "token"] : ["state", "endpoint", "error"];
  if (Object.keys(value).some((key) => !allowed.includes(key))) return false;
  if (!isState(value.state) || !isNullableText(value.error)) return false;
  if (value.state === "running") {
    if (!isLoopbackEndpoint(value.endpoint)) return false;
  } else if (value.endpoint !== null && value.endpoint !== undefined) {
    return false;
  }
  if (!allowsToken && Object.prototype.hasOwnProperty.call(value, "token")) return false;
  return value.token === undefined || isBearer(value.token);
}

function isState(value: unknown): value is DesktopLocalRestState {
  return value === "disabled" || value === "running" || value === "failed" || value === "recovery_required" || value === "transitioning";
}
function isNullableText(value: unknown): boolean { return value === undefined || value === null || (typeof value === "string" && /^[a-z_]{1,64}$/.test(value)); }
function isLoopbackEndpoint(value: unknown): value is string { return typeof value === "string" && /^http:\/\/127\.0\.0\.1:[1-9][0-9]{0,4}$/.test(value); }
function isBearer(value: unknown): value is string { return typeof value === "string" && /^[A-Za-z0-9_-]{32,256}$/.test(value); }
function isRecord(value: unknown): value is Record<string, unknown> { return typeof value === "object" && value !== null && !Array.isArray(value); }
