import assert from "node:assert/strict";
import test from "node:test";
import { listDesktopV2KnowledgeRelated, readDesktopV2Knowledge, searchDesktopV2Knowledge } from "../src/tauri_v2_knowledge_search_transport.ts";

test("v2 knowledge transport sends no workspace authority and accepts only safe response fields", async () => {
  const calls: unknown[] = [];
  const result = await searchDesktopV2Knowledge(async (command, args) => {
    calls.push({ command, args });
    return safeResponse();
  }, { query: "cabinet", sources: ["document"], limit: 10 });
  assert.equal(result?.items[0]?.resource, "resource:v1:abc_1");
  assert.deepEqual(calls, [{ command: "search_desktop_v2_knowledge", args: { request: { query: "cabinet", sources: ["document"], limit: 10, cursor: undefined } } }]);
});

test("v2 knowledge transport fails closed for raw locators", async () => {
  const result = await searchDesktopV2Knowledge(async () => ({ ...safeResponse(), data: { ...safeResponse().data, items: [{ ...safeResponse().data.items[0], path: "private/a.md" }] } }), { query: "cabinet", sources: ["document"], limit: 10 });
  assert.equal(result, undefined);
});

test("v2 current and related transport accept safe fields and reject raw locators", async () => {
  const current = await readDesktopV2Knowledge(async () => ({ ok: true, data: { resource: "resource:v1:abc_1", title: "Architecture", markdown: "# safe", sourceRevision: "source-revision:v1:ghi_3" } }), "resource:v1:abc_1");
  assert.equal(current?.markdown, "# safe");
  const related = await listDesktopV2KnowledgeRelated(async () => ({ ok: true, data: { items: [{ resource: "resource:v1:def_2", title: "Related", relationKind: "outgoing_link", path: "private.md" }], sourceRevision: "source-revision:v1:ghi_3" } }), "resource:v1:abc_1", 10);
  assert.equal(related, undefined);
});

function safeResponse() {
  return { ok: true, data: { items: [{ resource: "resource:v1:abc_1", title: "Architecture", snippet: "cabinet", citation: "citation:v1:def_2", source: "document", sourceRevision: "source-revision:v1:ghi_3" }], sourceRevision: "source-revision:v1:ghi_3", nextCursor: null } };
}
