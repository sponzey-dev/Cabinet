import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import {
  createMilkdownDocumentSurfaceAdapter,
} from "../src/milkdown_document_surface.ts";

test("Milkdown adapter exposes Cabinet syntax presentation from explicit dependencies", () => {
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "[[Target|대상]]",
    revision: 1,
    readOnly: false,
    onMarkdownChange() {},
    cabinetSyntax: {
      resolveDocumentLabel() {
        return { state: "Resolved", label: "대상" };
      },
      resolveAssetLabel() {
        return { state: "Missing", label: "찾을 수 없는 첨부" };
      },
      actions: {
        onOpenDocument() {},
        onOpenAssetPreview() {},
        onOpenSourceEditor() {},
      },
    },
  });

  assert.equal(adapter.cabinetSyntaxPresentation.tokens[0].displayLabel, "대상");
  adapter.applyMarkdownBody("![[asset:asset-secret|설계 파일]]", 2);
  assert.equal(adapter.cabinetSyntaxPresentation.tokens[0].kind, "asset_reference");
  assert.equal(adapter.cabinetSyntaxPresentation.tokens[0].displayLabel, "찾을 수 없는 첨부");
  assert.doesNotMatch(adapter.cabinetSyntaxPresentation.tokens[0].userFacingMarkup, /asset-secret/u);
});

test("Milkdown adapter delegates Cabinet syntax actions to the bridge callbacks", () => {
  const calls: string[] = [];
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "[[Target|대상]] ![[asset:asset-secret|설계 파일]]\n\n> [!NOTE]",
    revision: 1,
    readOnly: false,
    onMarkdownChange() {},
    cabinetSyntax: {
      resolveDocumentLabel() {
        return { state: "Resolved", label: "대상" };
      },
      resolveAssetLabel() {
        return { state: "Resolved", label: "설계 파일" };
      },
      actions: {
        onOpenDocument(target, label) {
          calls.push(`document:${target}:${label ?? ""}`);
        },
        onOpenAssetPreview(assetId, label) {
          calls.push(`asset:${assetId}:${label}`);
        },
        onOpenSourceEditor(range) {
          calls.push(`source:${range.start}:${range.end}`);
        },
      },
    },
  });

  const [wikilink, asset] = adapter.cabinetSyntaxPresentation.tokens;
  const [fallback] = adapter.cabinetSyntaxPresentation.fallbacks;

  assert.equal(adapter.handleCabinetSyntaxAction({ action: "OpenLinkedDocument", token: wikilink }).status, "Handled");
  assert.equal(adapter.handleCabinetSyntaxAction({ action: "OpenAssetPreview", token: asset }).status, "Handled");
  assert.equal(adapter.handleCabinetSyntaxAction({ action: "OpenSourceEditor", fallback }).status, "Handled");
  assert.deepEqual(calls, [
    "document:Target:대상",
    "asset:asset-secret:설계 파일",
    `source:${fallback.sourceRange.start}:${fallback.sourceRange.end}`,
  ]);
});

test("Milkdown adapter rejects Cabinet syntax actions when dependencies are not configured", () => {
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: "[[Target]]",
    revision: 1,
    readOnly: false,
    onMarkdownChange() {},
  });

  assert.deepEqual(adapter.cabinetSyntaxPresentation, { tokens: [], fallbacks: [] });
  assert.deepEqual(adapter.handleCabinetSyntaxAction({ action: "OpenSourceEditor" }), {
    status: "Rejected",
    errorCode: "CABINET_SYNTAX_ACTION_MISSING_SOURCE_RANGE",
  });
});

test("Milkdown adapter Cabinet syntax composition has no hidden provider configuration logging or I/O", async () => {
  const source = await readFile(new URL("../src/milkdown_document_surface.ts", import.meta.url), "utf8");

  assert.doesNotMatch(source, /process\.env|getRuntimeConfig|localStorage|fetch\(|invoke\(|fs\.|readFile|writeFile/u);
  assert.doesNotMatch(source, /console\.(log|debug|info|warn|error)/u);
  assert.doesNotMatch(source, /cabinetSyntaxProvider|editorProvider|featureFlag/u);
});
