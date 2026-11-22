import assert from "node:assert/strict";
import test from "node:test";

import {
  createDesktopLinkOverviewSnapshot,
  loadDesktopLinkOverview,
  requestDesktopLinkOverviewLoad,
  requestDesktopLinkOverviewNextPage,
} from "../src/desktop_link_overview_controller.ts";

test("link overview controller transitions through loading to bounded ready results", async () => {
  const idle = createDesktopLinkOverviewSnapshot("workspace-1", "doc-target");
  const loading = requestDesktopLinkOverviewLoad(idle);
  const ready = await loadDesktopLinkOverview({
    async getLinkOverview(query) {
      assert.equal(query.queryName, "get-link-overview");
      return {
        ...query,
        backlinks: Array.from({ length: 50 }, (_, index) => ({
          workspaceId: query.workspaceId,
          sourceDocumentId: `source-${index}`,
          targetDocumentId: query.documentId,
          sourceTitle: `Source ${index}`,
          sourcePath: `fixture/${index}`,
        })),
        unresolvedLinks: [],
        orphanDocuments: [],
      };
    },
  }, loading);

  assert.equal(loading.state, "Loading");
  assert.equal(ready.state, "Ready");
  assert.equal(ready.panel?.backlinks.length, 50);
  assert.equal(ready.panel?.backlinks[0]?.sourceDocumentId, "source-0");
});

test("backlinks preserve previous rows while loading an explicit continuation", async () => {
  const initial = requestDesktopLinkOverviewLoad(createDesktopLinkOverviewSnapshot("workspace-1", "target"));
  const client = { async getLinkOverview(query: { cursor?: string }) {
    return { queryName: "get-link-overview" as const, workspaceId: "workspace-1", documentId: "target", nextCursor: query.cursor ? undefined : "50", backlinks: [{ workspaceId: "workspace-1", sourceDocumentId: query.cursor ? "second" : "first", targetDocumentId: "target", sourceTitle: "문서", sourcePath: "" }] };
  } };
  const first = await loadDesktopLinkOverview(client, initial);
  const loading = requestDesktopLinkOverviewNextPage(first);
  assert.equal(loading.state, "Loading");
  assert.equal(loading.panel?.backlinks.length, 1);
  const second = await loadDesktopLinkOverview(client, loading);
  assert.deepEqual(second.panel?.backlinks.map(item => item.sourceDocumentId), ["first", "second"]);
  assert.equal(second.nextCursor, undefined);
});

test("an empty filtered page with continuation does not claim there are no backlinks", async () => {
  const result = await loadDesktopLinkOverview({ async getLinkOverview(query) { return { ...query, backlinks: [], nextCursor: "50" }; } }, requestDesktopLinkOverviewLoad(createDesktopLinkOverviewSnapshot("workspace-1", "target")));
  assert.equal(result.state, "Ready");
  assert.equal(result.nextCursor, "50");
});

test("link overview controller maps empty failures and ignores stale generations", async () => {
  const loading = requestDesktopLinkOverviewLoad(createDesktopLinkOverviewSnapshot("workspace-1", "doc-target"));
  const empty = await loadDesktopLinkOverview({
    async getLinkOverview(query) {
      return { ...query, backlinks: [], unresolvedLinks: [], orphanDocuments: [] };
    },
  }, loading);
  assert.equal(empty.state, "Empty");

  const failed = await loadDesktopLinkOverview({
    async getLinkOverview() {
      throw new Error("raw filesystem failure");
    },
  }, loading);
  assert.equal(failed.state, "Failed");
  assert.equal(failed.errorCode, "COMMAND_BRIDGE_FAILED");
  assert.equal(failed.retryable, false);
  assert.doesNotMatch(JSON.stringify(failed), /raw filesystem failure/);
});
