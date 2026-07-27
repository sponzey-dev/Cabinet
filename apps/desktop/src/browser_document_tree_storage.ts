import type { DesktopDocumentTreeStorage } from "./desktop_document_tree_preference.ts";

export interface BrowserDocumentTreeStorageHost {
  readonly localStorage: Storage;
}

export function createBrowserDocumentTreeStorage(
  host: BrowserDocumentTreeStorageHost | undefined,
): DesktopDocumentTreeStorage | undefined {
  if (!host) return undefined;
  try {
    return host.localStorage;
  } catch {
    return undefined;
  }
}
