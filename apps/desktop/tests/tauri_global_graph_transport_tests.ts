import assert from "node:assert/strict";
import test from "node:test";

import {
  DesktopGlobalGraphTransportError,
  createTauriGlobalGraphTransport,
} from "../src/tauri_global_graph_transport.ts";

const REVISION = "a".repeat(64);

test("global graph transport maps bounded request without fake center", async () => {
  let received: unknown;
  const client = createTauriGlobalGraphTransport(async (command, args) => {
    received = { command, args };
    return {
      ok: true,
      data: {
        status: "clean",
        nodes: [{
          id: "doc-1",
          kind: "document",
          label: "문서 1",
          breadcrumbLabel: "설계",
          availability: "available",
          canNavigate: true,
          tags: ["cabinet", "설계/문서"],
          createdAtEpochMs: 1_784_064_000_000,
        }],
        edges: [],
        candidateCount: 1,
        filteredCount: 0,
        sourceRevision: REVISION,
        complete: true,
        nextCursor: null,
      },
      retryable: false,
    };
  });

  const result = await client.getGlobalGraph({
    workspaceId: "workspace-1",
    includeUnresolved: true,
    includeAssets: false,
    showOrphans: true,
    existingDocumentsOnly: true,
    projectionLimit: 50,
    nodeLimit: 120,
    edgeLimit: 240,
  });

  assert.equal(result.nodes.length, 1);
  assert.equal(result.nodes[0]?.label, "문서 1");
  assert.deepEqual(result.nodes[0]?.tags, ["cabinet", "설계/문서"]);
  assert.equal(result.nodes[0]?.createdAtEpochMs, 1_784_064_000_000);
  assert.equal(result.sourceRevision, REVISION);
  assert.equal(result.complete, true);
  assert.equal("centerDocumentId" in result, false);
  assert.deepEqual(received, {
    command: "get_desktop_global_knowledge_graph",
    args: {
      request: {
        workspaceId: "workspace-1",
        includeUnresolved: true,
        includeAssets: false,
        showOrphans: true,
        existingDocumentsOnly: true,
        projectionLimit: 50,
        nodeLimit: 120,
        edgeLimit: 240,
      },
    },
  });
});

test("global graph transport forwards an explicit opaque continuation cursor", async () => {
  let received: unknown;
  const client = createTauriGlobalGraphTransport(async (_command, args) => {
    received = args;
    return {
      ok: true,
      data: {
        status: "clean",
        nodes: [],
        edges: [],
        candidateCount: 0,
        filteredCount: 0,
        sourceRevision: REVISION,
        complete: true,
        nextCursor: null,
      },
    };
  });

  await client.getGlobalGraph({
    workspaceId: "workspace-1",
    cursor: "v1.opaque.checksum",
    includeUnresolved: false,
    includeAssets: true,
    showOrphans: false,
    existingDocumentsOnly: true,
    projectionLimit: 50,
    nodeLimit: 120,
    edgeLimit: 240,
  });

  assert.deepEqual(received, {
    request: {
      workspaceId: "workspace-1",
      cursor: "v1.opaque.checksum",
      includeUnresolved: false,
      includeAssets: true,
      showOrphans: false,
      existingDocumentsOnly: true,
      projectionLimit: 50,
      nodeLimit: 120,
      edgeLimit: 240,
    },
  });
});

test("global graph transport rejects graph nodes without safe display fields", async () => {
  const client = createTauriGlobalGraphTransport(async () => ({
    ok: true,
    data: {
      status: "clean",
      nodes: [{ id: "private-id", kind: "document" }],
      edges: [],
      candidateCount: 1,
      filteredCount: 0,
      sourceRevision: REVISION,
      complete: true,
    },
  }));

  await assert.rejects(
    client.getGlobalGraph({
      workspaceId: "workspace-1",
      includeUnresolved: true,
      includeAssets: false,
      showOrphans: true,
      existingDocumentsOnly: true,
      projectionLimit: 50,
      nodeLimit: 120,
      edgeLimit: 240,
    }),
    (error: unknown) => error instanceof DesktopGlobalGraphTransportError
      && error.code === "COMMAND_BRIDGE_FAILED",
  );
});

test("global graph transport rejects malformed or unbounded tag metadata", async () => {
  for (const tags of [["Cabinet"], ["123"], ["bad//tag"], Array.from({ length: 65 }, (_, index) => `tag-${index}`)]) {
    const client = createTauriGlobalGraphTransport(async () => ({
      ok: true,
      data: {
        status: "clean",
        nodes: [{
          id: "doc-1", kind: "document", label: "문서", breadcrumbLabel: "",
          availability: "available", canNavigate: true, tags,
        }],
        edges: [],
        candidateCount: 1,
        filteredCount: 0,
        sourceRevision: REVISION,
        complete: true,
      },
    }));
    await assert.rejects(
      client.getGlobalGraph({
        workspaceId: "workspace-1", includeUnresolved: true, includeAssets: false,
        showOrphans: true, existingDocumentsOnly: true,
        projectionLimit: 50, nodeLimit: 120, edgeLimit: 240,
      }),
      (error: unknown) => error instanceof DesktopGlobalGraphTransportError
        && error.code === "COMMAND_BRIDGE_FAILED",
    );
  }
});

test("global graph transport rejects invalid optional creation timestamps", async () => {
  for (const createdAtEpochMs of [0, -1, 1.5, Number.MAX_SAFE_INTEGER + 1]) {
    const client = createTauriGlobalGraphTransport(async () => ({
      ok: true,
      data: {
        status: "clean",
        nodes: [{
          id: "doc-1", kind: "document", label: "문서", breadcrumbLabel: "",
          availability: "available", canNavigate: true, tags: [], createdAtEpochMs,
        }],
        edges: [], candidateCount: 1, filteredCount: 0,
        sourceRevision: REVISION, complete: true,
      },
    }));
    await assert.rejects(
      client.getGlobalGraph({
        workspaceId: "workspace-1", includeUnresolved: true, includeAssets: false,
        showOrphans: true, existingDocumentsOnly: true,
        projectionLimit: 50, nodeLimit: 120, edgeLimit: 240,
      }),
      (error: unknown) => error instanceof DesktopGlobalGraphTransportError
        && error.code === "COMMAND_BRIDGE_FAILED",
    );
  }
});

test("global graph transport rejects malformed completion invariants", async () => {
  const responses = [
    {
      ok: true,
      data: {
        status: "clean",
        nodes: [],
        edges: [],
        candidateCount: 0,
        filteredCount: 0,
        sourceRevision: REVISION,
        complete: false,
        nextCursor: null,
      },
    },
    {
      ok: true,
      data: {
        status: "clean",
        nodes: [],
        edges: [],
        candidateCount: 0,
        filteredCount: 0,
        sourceRevision: REVISION,
        complete: true,
        nextCursor: "v1.unexpected.checksum",
      },
    },
    {
      ok: true,
      data: {
        status: "clean",
        nodes: [],
        edges: [],
        candidateCount: 0,
        filteredCount: 0,
        sourceRevision: "",
        complete: true,
        nextCursor: null,
      },
    },
  ];

  for (const response of responses) {
    const client = createTauriGlobalGraphTransport(async () => response);
    await assert.rejects(
      client.getGlobalGraph({
        workspaceId: "workspace-1",
        includeUnresolved: true,
        includeAssets: false,
        showOrphans: true,
        existingDocumentsOnly: true,
        projectionLimit: 50,
        nodeLimit: 120,
        edgeLimit: 240,
      }),
      (error: unknown) => error instanceof DesktopGlobalGraphTransportError
        && error.code === "COMMAND_BRIDGE_FAILED",
    );
  }
});
