import assert from "node:assert/strict";
import test from "node:test";
import { readFile } from "node:fs/promises";

const source = await readFile(
  new URL("../src/desktop_entry.ts", import.meta.url),
  "utf8",
);

test("desktop root owns one typed Graph refresh coordinator lifecycle", () => {
  assert.match(source, /createGraphRefreshCoordinator/);
  assert.match(source, /graphRefreshCoordinatorRef/);
  assert.match(source, /graphRefreshCoordinatorRef\.current\?\.dispose\(\)/);
  assert.doesNotMatch(source, /refreshVisibleKnowledgeSurfaces/);
});

test("desktop projection completion creates and drains a typed refresh request", () => {
  assert.match(source, /result\.state === "Completed"/);
  assert.match(source, /sourceRevision: result\.sourceRevision/);
  assert.match(source, /createGraphRefreshRequest/);
  assert.match(source, /\.request\(request,/);
  assert.match(source, /\.runPending\(\)/);
});

test("desktop durable mutation call sites identify create, save, restore, and asset causes", () => {
  for (const cause of [
    "DocumentCreated",
    "CurrentVersionCommitted",
    "AssetAssociationChanged",
  ]) {
    assert.match(source, new RegExp(`"${cause}"`));
  }
  assert.match(
    source,
    /synchronizeDocumentKnowledgeSurfaces\(\s*snapshot\.workspaceId,\s*snapshot\.documentId,\s*"CurrentVersionCommitted"/,
  );
  assert.match(
    source,
    /synchronizeDocumentKnowledgeSurfaces\(\s*snapshot\.workspaceId,\s*snapshot\.documentId,\s*"AssetAssociationChanged"/,
  );
});

test("desktop delete flow guards identity then clears selection and requests document-deleted refresh", () => {
  assert.match(source, /desktopClient\.deleteDocument\(\{/);
  assert.match(source, /expectedVersionId:\s*deleting\.expectedVersionId/);
  assert.match(source, /authoringController\.closeDeletedDocument\(\{/);
  assert.match(source, /cause:\s*"DocumentDeleted"/);
  assert.match(source, /documentLinkSuggestionProvider\?\.invalidate\(\)/);
  assert.match(source, /requestDesktopRoute\(\{\s*kind:\s*"Document"\s*\}/);
  assert.match(source, /await loadHome\(true\)/);
});

test("desktop route-aware executor avoids duplicate Global and Home refresh queries", () => {
  assert.match(source, /visible\.kind === "Graph".*query\.scope === "global"/s);
  assert.match(source, /visible\.kind === "Home"/);
  assert.match(source, /async refreshLocal\(centerDocumentId\).*visible\.kind === "Document"/s);
});
