import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

test("successful attachment mutations synchronize the current document graph projection", async () => {
  const source = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");

  assert.match(source, /from "\.\/desktop_projection_synchronizer\.ts"/);
  assert.match(source, /const synchronizeAssetProjection = useCallback/);
  assert.match(source, /result\.importState === "Completed"[\s\S]*await synchronizeAssetProjection\(result\)/);
  assert.match(source, /result\.mutationState === "Idle"[\s\S]*await synchronizeAssetProjection\(result\)/);
  assert.match(source, /completion\.documentAssets[\s\S]*await synchronizeAssetProjection\(completion\.documentAssets\)/);
  assert.match(source, /const synchronizeAssetProjection = useCallback[\s\S]*?synchronizeDocumentKnowledgeSurfaces\(/);
});

test("attachment projection synchronization is skipped without an exact document identity", async () => {
  const source = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");

  assert.match(source, /snapshot\.scope !== "Document" \|\| !snapshot\.documentId/);
  assert.match(source, /snapshot\.workspaceId,\s*snapshot\.documentId/);
});

test("attachment completion reconciles the authoring version before automatic image-reference edits", async () => {
  const source = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");
  const start = source.indexOf('if (result.importState === "Completed")', source.indexOf('const runAssetImport ='));
  const end = source.indexOf('const runInlineImageAutoRegistration =', start);
  const completion = source.slice(start, end);
  const reconciliation = completion.indexOf('await synchronizeAssetProjection(result)');
  const append = completion.indexOf('appendCompletedImageAssetReferences(');
  assert.ok(reconciliation >= 0 && reconciliation < append, "readback must precede an edit that could start autosave");
  assert.match(completion, /authoringSynchronized && authoringController/);
  const callback = source.slice(source.indexOf('const synchronizeAssetProjection ='), source.indexOf('const openDocumentAssetLibrary ='));
  assert.match(callback, /await authoringController\.synchronizeAttachmentRevision\(/);
  assert.match(callback, /setAuthoringSnapshot\(reconciled\.snapshot\)/);
  assert.match(callback, /authoringSynchronized = reconciled\.accepted/);
});

test("inline image completion adopts each committed version and guards captured source before editing", async () => {
  const source = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");
  const start = source.indexOf('const runInlineImageAutoRegistration =');
  const end = source.indexOf('const acceptsDocumentAttachmentDrop =', start);
  const inline = source.slice(start, end);
  assert.match(inline, /let expectedCurrentVersionToken = currentDocument\.versionId\.trim\(\)/);
  assert.match(inline, /await authoringController\.synchronizeAttachmentRevision\(/);
  assert.match(inline, /expectedCurrentVersionToken = reconciled\.snapshot\.expectedVersionId/);
  assert.match(inline, /latest\.revision !== snapshot\.revision/);
  assert.ok(inline.indexOf('latest.revision !== snapshot.revision') < inline.indexOf('authoringController.changeContent(canonicalBody)'));
  assert.match(inline, /latest\.documentId !== snapshot\.documentId/);
});
