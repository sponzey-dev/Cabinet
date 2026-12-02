import assert from "node:assert/strict";
import test from "node:test";
import { readFile } from "node:fs/promises";

test("Inbox presentation uses safe IPC fields and explicit pagination", async () => {
  const source = await readFile(new URL("../src/inbox_surface.ts", import.meta.url), "utf8");
  assert.match(source, /get_desktop_inbox/);
  assert.match(source, /"더 보기"/);
  assert.match(source, /"새 Inbox 항목이 없습니다\."/);
  assert.match(source, /resolve_desktop_inbox_document/);
  assert.doesNotMatch(source, /dangerouslySetInnerHTML|item\.(body|path|documentId)/);
});
