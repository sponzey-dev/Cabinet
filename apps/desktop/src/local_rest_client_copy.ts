import type { LocalRestSettingsState } from "./local_rest_settings_controller.ts";

export interface LocalRestClipboardWriter {
  writeText(value: string): Promise<boolean>;
}

export type LocalRestClientCopyValue = "endpoint" | "token";
export type LocalRestClientCopyResult = "copied" | "failed";

/** Writes a currently visible local client value without reading clipboard state or retaining its contents. */
export async function copyLocalRestClientValue(
  state: LocalRestSettingsState,
  value: LocalRestClientCopyValue,
  writer: LocalRestClipboardWriter,
): Promise<LocalRestClientCopyResult> {
  const candidate = value === "endpoint" ? state.endpoint : state.token;
  if (value === "endpoint" ? !isLoopbackEndpoint(candidate) : !isBearer(candidate)) return "failed";
  return await writer.writeText(candidate) ? "copied" : "failed";
}

function isLoopbackEndpoint(value: unknown): value is string {
  return typeof value === "string" && /^http:\/\/127\.0\.0\.1:[1-9][0-9]{0,4}$/.test(value);
}

function isBearer(value: unknown): value is string {
  return typeof value === "string" && /^[A-Za-z0-9_-]{32,256}$/.test(value);
}
