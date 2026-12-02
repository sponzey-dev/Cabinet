import assert from "node:assert/strict";
import test from "node:test";
import { createTauriDocumentBacklinksClient } from "../src/tauri_document_backlinks_transport.ts";
import { createDesktopLinkOverviewSnapshot, loadDesktopLinkOverview, requestDesktopLinkOverviewLoad } from "../src/desktop_link_overview_controller.ts";

const query = { queryName: "get-link-overview" as const, workspaceId: "workspace-1", documentId: "target" };
const data = { ...query, backlinks: [{ workspaceId: "workspace-1", sourceDocumentId: "source", targetDocumentId: "target", sourceTitle: "현재 제목", sourcePath: "문서" }] };

test("native backlinks reach the actual document controller without fabricated legacy sections", async () => {
  const calls: unknown[] = [];
  const client = createTauriDocumentBacklinksClient(async (command, args) => {
    calls.push({ command, args });
    return { ok: true, data };
  });
  const result = await loadDesktopLinkOverview(client, requestDesktopLinkOverviewLoad(createDesktopLinkOverviewSnapshot("workspace-1", "target")));
  assert.equal(result.state, "Ready");
  assert.equal(result.panel?.backlinks[0]?.sourceTitle, "현재 제목");
  assert.deepEqual(calls, [{ command: "get_desktop_document_backlinks", args: { request: { workspaceId: "workspace-1", documentId: "target", cursor: null, limit: 50 } } }]);
});

test("native empty backlinks are a successful empty controller result", async () => {
  const client = createTauriDocumentBacklinksClient(async () => ({ ok: true, data: { ...query, backlinks: [] } }));
  const result = await loadDesktopLinkOverview(client, requestDesktopLinkOverviewLoad(createDesktopLinkOverviewSnapshot("workspace-1", "target")));
  assert.equal(result.state, "Empty");
});

test("backlink continuation is passed explicitly without changing document identity", async () => {
  const calls: unknown[] = [];
  const client = createTauriDocumentBacklinksClient(async (_command, args) => { calls.push(args); return { ok: true, data: { ...query, backlinks: [] } }; });
  await client.getLinkOverview({ ...query, cursor: "50" });
  assert.deepEqual(calls, [{ request: { workspaceId: "workspace-1", documentId: "target", cursor: "50", limit: 50 } }]);
});

test("backlink transport rejects invalid identity and mismatched or malformed native results", async () => {
  let calls = 0;
  const valid = createTauriDocumentBacklinksClient(async () => { calls += 1; return { ok: true, data }; });
  await assert.rejects(valid.getLinkOverview({ ...query, documentId: " " }), { code: "COMMAND_BRIDGE_FAILED" });
  assert.equal(calls, 0);
  for (const invalid of [
    { ...data, documentId: "other" },
    { ...data, workspaceId: "other" },
    { ...data, backlinks: [{ ...data.backlinks[0], targetDocumentId: "other" }] },
    { ...data, backlinks: [{ ...data.backlinks[0], sourceTitle: "" }] },
    { ...data, backlinks: [{ ...data.backlinks[0], body: "private" }] },
    { ...data, backlinks: [data.backlinks[0], data.backlinks[0]] },
    { ...data, backlinks: undefined },
  ]) {
    const client = createTauriDocumentBacklinksClient(async () => ({ ok: true, data: invalid }));
    await assert.rejects(client.getLinkOverview(query), { code: "COMMAND_BRIDGE_FAILED" });
  }
});

test("native failures preserve typed retryability and discard raw exception detail", async () => {
  const client = createTauriDocumentBacklinksClient(async () => ({ ok: false, errorCode: "LINK_OVERVIEW_PROJECTION_UNAVAILABLE", retryable: true }));
  await assert.rejects(client.getLinkOverview(query), { code: "LINK_OVERVIEW_PROJECTION_UNAVAILABLE", retryable: true });
  const throwing = createTauriDocumentBacklinksClient(async () => { throw new Error("private path and body"); });
  await assert.rejects(throwing.getLinkOverview(query), error => (error as Error).message.includes("COMMAND_BRIDGE_FAILED") && !(error as Error).message.includes("private"));
});
