import assert from "node:assert/strict";
import test from "node:test";

import { createBrowserDocumentTreeStorage } from "../src/browser_document_tree_storage.ts";

test("browser document tree storage accepts an explicit bootstrap host", () => {
  const values = new Map<string, string>();
  const storage = {
    get length() { return values.size; },
    clear() { values.clear(); },
    getItem(key: string) { return values.get(key) ?? null; },
    key(index: number) { return [...values.keys()][index] ?? null; },
    removeItem(key: string) { values.delete(key); },
    setItem(key: string, value: string) { values.set(key, value); },
  };

  const result = createBrowserDocumentTreeStorage({ localStorage: storage });

  assert.equal(result, storage);
});

test("browser document tree storage fails closed when host storage is unavailable", () => {
  assert.equal(createBrowserDocumentTreeStorage(undefined), undefined);
  assert.equal(createBrowserDocumentTreeStorage({
    get localStorage(): Storage {
      throw new Error("blocked");
    },
  }), undefined);
});
