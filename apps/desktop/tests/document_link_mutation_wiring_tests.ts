import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

test("desktop document create and successful save invalidate the injected suggestion catalog", async () => {
  const source = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");
  const createFlow = source.match(
    /const createNewDocument = useCallback\([\s\S]*?\n  \}, \[[^\]]*\]\);/u,
  )?.[0] ?? "";
  const saveFlow = source.match(
    /const runAuthoringSave = useCallback\([\s\S]*?\n  \}, \[[^\]]*\]\);/u,
  )?.[0] ?? "";

  assert.match(
    createFlow,
    /synchronizeDocumentKnowledgeSurfaces\([\s\S]*?documentLinkSuggestionProvider\?\.invalidate\(\)/u,
  );
  assert.match(
    saveFlow,
    /saveState === DocumentSaveCoordinatorState\.Saved[\s\S]*?synchronizeDocumentKnowledgeSurfaces[\s\S]*?documentLinkSuggestionProvider\?\.invalidate\(\)/u,
  );
  assert.doesNotMatch(
    source,
    /setInterval\(|dispatchEvent\(new CustomEvent|addEventListener\(["']document-catalog/u,
  );
});
