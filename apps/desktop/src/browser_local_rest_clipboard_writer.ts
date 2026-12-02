import type { LocalRestClipboardWriter } from "./local_rest_client_copy.ts";

export interface BrowserClipboardWritePort {
  writeText(value: string): Promise<void>;
}

/** Browser adapter for explicit clipboard writes; it never reads clipboard content or history. */
export function createBrowserLocalRestClipboardWriter(
  clipboard: BrowserClipboardWritePort | undefined,
): LocalRestClipboardWriter {
  return Object.freeze({
    async writeText(value: string): Promise<boolean> {
      if (!clipboard) return false;
      try {
        await clipboard.writeText(value);
        return true;
      } catch {
        return false;
      }
    },
  });
}
