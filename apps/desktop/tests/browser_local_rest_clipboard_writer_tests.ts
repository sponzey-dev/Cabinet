import assert from "node:assert/strict";
import test from "node:test";

import { createBrowserLocalRestClipboardWriter } from "../src/browser_local_rest_clipboard_writer.ts";

test("browser local REST clipboard adapter writes explicitly and fails closed without reading", async () => {
  const writes: string[] = [];
  const writer = createBrowserLocalRestClipboardWriter({ writeText: async (value) => { writes.push(value); } });
  assert.equal(await writer.writeText("http://127.0.0.1:43123"), true);
  assert.deepEqual(writes, ["http://127.0.0.1:43123"]);
  assert.equal(await createBrowserLocalRestClipboardWriter(undefined).writeText("x"), false);
});
