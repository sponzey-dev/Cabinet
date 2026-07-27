import assert from "node:assert/strict";
import test from "node:test";

import {
  GraphRefreshContractError,
  completeGraphRefreshRequest,
  createGraphRefreshQueue,
  createGraphRefreshRequest,
  decideGraphRefreshTargets,
  enqueueGraphRefreshRequest,
} from "../src/graph_refresh_contract.ts";

const REVISION_A = "a".repeat(64);
const REVISION_B = "b".repeat(64);

test("Graph refresh targets global, home, and the active local center", () => {
  const request = createGraphRefreshRequest({
    workspaceId: "workspace-1",
    sourceRevision: REVISION_A,
    cause: "CurrentVersionCommitted",
    affectedDocumentId: "doc-1",
  });
  const decision = decideGraphRefreshTargets(request, { activeLocalCenterId: "doc-2" });

  assert.deepEqual(decision, {
    refreshGlobal: true,
    refreshHomeSummary: true,
    refreshLocalCenter: "doc-2",
    closeLocalCenter: false,
    invalidateAppearanceOnly: false,
  });
});

test("Graph refresh closes a deleted active center without selecting another document", () => {
  const request = createGraphRefreshRequest({
    workspaceId: "workspace-1",
    sourceRevision: REVISION_A,
    cause: "DocumentDeleted",
    affectedDocumentId: "doc-1",
  });
  const decision = decideGraphRefreshTargets(request, { activeLocalCenterId: "doc-1" });

  assert.equal(decision.refreshLocalCenter, undefined);
  assert.equal(decision.closeLocalCenter, true);
  assert.equal(decision.refreshGlobal, true);
  assert.equal(decision.refreshHomeSummary, true);
});

test("Graph refresh request rejects invalid identity and unsupported causes", () => {
  assert.throws(
    () => createGraphRefreshRequest({
      workspaceId: " ",
      sourceRevision: REVISION_A,
      cause: "DocumentCreated",
      affectedDocumentId: "doc-1",
    }),
    (error: unknown) => error instanceof GraphRefreshContractError
      && error.code === "GRAPH_REFRESH_IDENTITY_INVALID",
  );
  assert.throws(
    () => createGraphRefreshRequest({
      workspaceId: "workspace-1",
      sourceRevision: "\u0000",
      cause: "ProjectionRepaired",
    }),
    (error: unknown) => error instanceof GraphRefreshContractError
      && error.code === "GRAPH_REFRESH_IDENTITY_INVALID",
  );
  assert.throws(
    () => createGraphRefreshRequest({
      workspaceId: "workspace-1",
      sourceRevision: "not-a-revision",
      cause: "Unknown" as "DocumentCreated",
    }),
    (error: unknown) => error instanceof GraphRefreshContractError
      && error.code === "GRAPH_REFRESH_CAUSE_INVALID",
  );
});

test("Graph refresh queue deduplicates one durable revision and keeps the latest generation", () => {
  const firstRequest = createGraphRefreshRequest({
    workspaceId: "workspace-1",
    sourceRevision: REVISION_A,
    cause: "DocumentCreated",
    affectedDocumentId: "doc-1",
  });
  const sameRevision = createGraphRefreshRequest({
    workspaceId: "workspace-1",
    sourceRevision: REVISION_A,
    cause: "LinkProjectionReplaced",
    affectedDocumentId: "doc-1",
  });
  const newerRevision = createGraphRefreshRequest({
    workspaceId: "workspace-1",
    sourceRevision: REVISION_B,
    cause: "AssetAssociationChanged",
    affectedDocumentId: "doc-2",
  });

  const first = enqueueGraphRefreshRequest(createGraphRefreshQueue(), firstRequest);
  const deduplicated = enqueueGraphRefreshRequest(first, sameRevision);
  const newer = enqueueGraphRefreshRequest(deduplicated, newerRevision);

  assert.equal(first.generation, 1);
  assert.strictEqual(deduplicated, first);
  assert.equal(newer.generation, 2);
  assert.strictEqual(newer.pending, newerRevision);
  assert.strictEqual(completeGraphRefreshRequest(newer, 1), newer);
  assert.equal(completeGraphRefreshRequest(newer, 2).pending, undefined);
});

test("Graph refresh requests contain no document body, title, path, or user label", () => {
  const request = createGraphRefreshRequest({
    workspaceId: "workspace-1",
    sourceRevision: REVISION_A,
    cause: "DerivedTitleChanged",
    affectedDocumentId: "doc-1",
  });
  const serialized = JSON.stringify(request);

  assert.equal(serialized.includes("title"), false);
  assert.equal(serialized.includes("body"), false);
  assert.equal(serialized.includes("path"), false);
  assert.deepEqual(Object.keys(request).sort(), [
    "affectedDocumentId",
    "cause",
    "sourceRevision",
    "workspaceId",
  ]);
});
