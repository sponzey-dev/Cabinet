import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import {
  createMilkdownCabinetSyntaxPresentation,
} from "../src/milkdown_cabinet_syntax_contract.ts";
import {
  createMilkdownCabinetAssetPluginContract,
} from "../src/milkdown_cabinet_asset_plugin.ts";
import {
  createMilkdownCabinetFallbackPluginContract,
} from "../src/milkdown_cabinet_fallback_plugin.ts";
import {
  createMilkdownCabinetWikilinkPluginContract,
} from "../src/milkdown_cabinet_wikilink_plugin.ts";
import {
  createMilkdownCabinetSyntaxActionBridge,
} from "../src/milkdown_cabinet_action_bridge.ts";

test("Milkdown Cabinet plugin skeletons expose stable names token kinds and actions", () => {
  assert.deepEqual(createMilkdownCabinetWikilinkPluginContract(), {
    pluginName: "cabinet-wikilink-chip",
    tokenKind: "wikilink",
    supportedActions: ["OpenLinkedDocument", "OpenSourceEditor"],
  });
  assert.deepEqual(createMilkdownCabinetAssetPluginContract(), {
    pluginName: "cabinet-asset-reference-chip",
    tokenKind: "asset_reference",
    supportedActions: ["OpenAssetPreview", "OpenSourceEditor"],
  });
  assert.deepEqual(createMilkdownCabinetFallbackPluginContract(), {
    pluginName: "cabinet-source-fallback",
    tokenKind: "source_fallback",
    supportedActions: ["OpenSourceEditor"],
  });
});

test("Milkdown Cabinet action bridge dispatches chip actions through explicit callbacks", () => {
  const calls: string[] = [];
  const bridge = createMilkdownCabinetSyntaxActionBridge({
    onOpenDocument(target, label) {
      calls.push(`document:${target}:${label ?? ""}`);
    },
    onOpenAssetPreview(assetId, label) {
      calls.push(`asset:${assetId}:${label}`);
    },
    onOpenSourceEditor(range) {
      calls.push(`source:${range.start}:${range.end}`);
    },
  });
  const presentation = createMilkdownCabinetSyntaxPresentation({
    source: "[[Target|대상]] ![[asset:asset-secret|설계 파일]]\n\n> [!NOTE]",
    resolveDocumentLabel() {
      return { state: "Resolved", label: "대상" };
    },
    resolveAssetLabel() {
      return { state: "Resolved", label: "설계 파일" };
    },
  });

  const wikilink = bridge.handleAction({ action: "OpenLinkedDocument", token: presentation.tokens[0] });
  const asset = bridge.handleAction({ action: "OpenAssetPreview", token: presentation.tokens[1] });
  const fallback = bridge.handleAction({ action: "OpenSourceEditor", fallback: presentation.fallbacks[0] });

  assert.deepEqual([wikilink.status, asset.status, fallback.status], ["Handled", "Handled", "Handled"]);
  assert.deepEqual(calls, [
    "document:Target:대상",
    "asset:asset-secret:설계 파일",
    `source:${presentation.fallbacks[0].sourceRange.start}:${presentation.fallbacks[0].sourceRange.end}`,
  ]);
});

test("Milkdown Cabinet action bridge rejects mismatched or uncertain action payloads", () => {
  const bridge = createMilkdownCabinetSyntaxActionBridge({
    onOpenDocument() { throw new Error("must not be called"); },
    onOpenAssetPreview() { throw new Error("must not be called"); },
    onOpenSourceEditor() { throw new Error("must not be called"); },
  });
  const presentation = createMilkdownCabinetSyntaxPresentation({
    source: "[[Target]]",
    resolveDocumentLabel() {
      return { state: "Resolved", label: "Target" };
    },
    resolveAssetLabel() {
      return { state: "Missing", label: "찾을 수 없는 첨부" };
    },
  });

  assert.deepEqual(bridge.handleAction({ action: "OpenAssetPreview", token: presentation.tokens[0] }), {
    status: "Rejected",
    errorCode: "CABINET_SYNTAX_ACTION_TOKEN_MISMATCH",
  });
  assert.deepEqual(bridge.handleAction({ action: "OpenSourceEditor" }), {
    status: "Rejected",
    errorCode: "CABINET_SYNTAX_ACTION_MISSING_SOURCE_RANGE",
  });
});

test("Milkdown Cabinet plugin bridge source files do not perform hidden I/O configuration or logging", async () => {
  const files = [
    "../src/milkdown_cabinet_wikilink_plugin.ts",
    "../src/milkdown_cabinet_asset_plugin.ts",
    "../src/milkdown_cabinet_fallback_plugin.ts",
    "../src/milkdown_cabinet_action_bridge.ts",
  ];

  for (const file of files) {
    const source = await readFile(new URL(file, import.meta.url), "utf8");
    assert.doesNotMatch(source, /process\.env|getRuntimeConfig|localStorage|fetch\(|invoke\(|fs\.|readFile|writeFile/u, file);
    assert.doesNotMatch(source, /console\.(log|debug|info|warn|error)/u, file);
    assert.doesNotMatch(source, /@tauri|@milkdown\/core|@milkdown\/prose/u, file);
  }
});
