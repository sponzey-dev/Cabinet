import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import {
  createMilkdownCabinetSyntaxPresentation,
  presentCabinetMarkdownForEditor,
  presentCabinetMarkdownForEditorWithRegistry,
  restoreCabinetMarkdownSyntax,
  restoreCabinetMarkdownSyntaxWithRegistry,
  serializeMilkdownCabinetSyntaxToken,
} from "../src/milkdown_cabinet_syntax_contract.ts";

test("Milkdown Cabinet syntax contract renders wikilinks as safe chips while preserving source", () => {
  const source = "문서 연결: [[Target Document|대상 문서]] 그리고 [[Missing Document]]";
  const presentation = createMilkdownCabinetSyntaxPresentation({
    source,
    resolveDocumentLabel(target) {
      if (target === "Target Document") return { state: "Resolved", label: "대상 문서" };
      return { state: "Missing", label: "찾을 수 없는 문서" };
    },
    resolveAssetLabel() {
      return { state: "Missing", label: "찾을 수 없는 첨부" };
    },
  });

  assert.deepEqual(presentation.tokens.map((token) => token.kind), ["wikilink", "wikilink"]);
  assert.deepEqual(presentation.tokens.map((token) => token.displayState), ["Resolved", "Missing"]);
  assert.equal(presentation.tokens[0].displayLabel, "대상 문서");
  assert.equal(presentation.tokens[0].sourceText, "[[Target Document|대상 문서]]");
  assert.equal(serializeMilkdownCabinetSyntaxToken(presentation.tokens[0]), "[[Target Document|대상 문서]]");
  assert.equal(serializeMilkdownCabinetSyntaxToken(presentation.tokens[1]), "[[Missing Document]]");

  const userFacing = presentation.tokens.map((token) => token.userFacingMarkup).join("\n");
  assert.doesNotMatch(userFacing, /doc-|asset-|[a-f0-9]{8}-[a-f0-9-]{27,}|\.md\b|\/Users\//iu);
});

test("Milkdown Cabinet syntax contract restores escaped wikilink source from editor export", () => {
  const exported = [
    "# 문서",
    "",
    "\\[\\[Target Document]]",
    "!\\[\\[asset:asset-1|설계 파일]]",
  ].join("\n");

  assert.equal(
    restoreCabinetMarkdownSyntax(exported),
    [
      "# 문서",
      "",
      "[[Target Document]]",
      "![[asset:asset-1|설계 파일]]",
    ].join("\n"),
  );
});

test("Milkdown Cabinet syntax contract rejects unstable blob image sources from editor export", () => {
  const exported = [
    "# 문서",
    "",
    "![첨부 이미지](blob:http://localhost:5173/e1a3fb11-b5f3-4956-9c57-fc99e8c607cd)",
  ].join("\n");

  assert.equal(
    restoreCabinetMarkdownSyntax(exported),
    [
      "# 문서",
      "",
      "> 첨부 이미지 파일은 아직 문서 첨부로 저장되지 않았습니다. 오른쪽 첨부 파일에서 다시 추가하세요.",
    ].join("\n"),
  );
});

test("Milkdown Cabinet syntax contract rejects incomplete image upload placeholders from editor export", () => {
  const exported = [
    "# 문서",
    "",
    "![1.00]()",
  ].join("\n");

  assert.equal(
    restoreCabinetMarkdownSyntax(exported),
    [
      "# 문서",
      "",
      "> 1.00 파일은 아직 문서 첨부로 저장되지 않았습니다. 오른쪽 첨부 파일에서 다시 추가하세요.",
    ].join("\n"),
  );
});

test("Milkdown Cabinet syntax contract presents image assets as data URL images and restores canonical source", () => {
  const canonical = "# 문서\n\n![[asset:asset-image|첨부 이미지]]";
  const presented = presentCabinetMarkdownForEditor(canonical, {
    resolveAssetPreviewDataUrl(assetId) {
      assert.equal(assetId, "asset-image");
      return "data:image/png;base64,AA==";
    },
  });

  assert.equal(presented, "# 문서\n\n![첨부 이미지](data:image/png;base64,AA==)");
  assert.doesNotMatch(presented, /cabinet-asset:|asset-image/u);
  const result = presentCabinetMarkdownForEditorWithRegistry(canonical, {
    resolveAssetPreviewDataUrl() {
      return "data:image/png;base64,AA==";
    },
  });
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry(result.markdown, result.assetImageRegistry), canonical);
});

test("Milkdown Cabinet syntax contract restores legacy title markers without exposing them again", () => {
  const legacy = '# 문서\n\n![첨부 이미지](data:image/png;base64,AA== "cabinet-asset:asset-image")';
  const canonical = "# 문서\n\n![[asset:asset-image|첨부 이미지]]";
  const presented = presentCabinetMarkdownForEditor(restoreCabinetMarkdownSyntax(legacy), {
    resolveAssetPreviewDataUrl() {
      return "data:image/png;base64,AA==";
    },
  });

  assert.equal(restoreCabinetMarkdownSyntax(legacy), canonical);
  assert.equal(presented, "# 문서\n\n![첨부 이미지](data:image/png;base64,AA==)");
  assert.doesNotMatch(presented, /cabinet-asset:|asset-image/u);
});

test("Milkdown Cabinet syntax contract avoids broken editor images when preview is unavailable", () => {
  const canonical = "본문\n\n![[asset:asset-image|첨부 이미지]]";
  const presented = presentCabinetMarkdownForEditor(canonical, {
    resolveAssetPreviewDataUrl() {
      return undefined;
    },
  });

  assert.match(
    presented,
    /^본문\n\n!\[첨부 이미지\]\(data:image\/svg\+xml;base64,[a-z0-9+/=]+\)$/iu,
  );
  assert.doesNotMatch(presented, /cabinet-asset:|asset-image/u);
  assert.doesNotMatch(presented, /Upload file|paste link|blob:/u);
  const result = presentCabinetMarkdownForEditorWithRegistry(canonical, {
    resolveAssetPreviewDataUrl() {
      return undefined;
    },
  });
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry(result.markdown, result.assetImageRegistry), canonical);
});

test("unavailable inline asset preview gives connection guidance without claiming an active load", () => {
  const canonical = "문서\n\n![[asset:unlinked-image|공유 <이미지> & 자료]]\n\n보존할 본문";
  const result = presentCabinetMarkdownForEditorWithRegistry(canonical, {
    resolveAssetPreviewDataUrl() { return undefined; },
  });
  const placeholder = result.assetImageRegistry[0].source;
  const svg = Buffer.from(placeholder.split(",")[1], "base64").toString("utf8");

  assert.doesNotMatch(svg, /불러오는 중|로딩|loading/iu);
  assert.match(svg, /첨부 파일에서 연결을 확인하세요/u);
  assert.match(svg, /공유 &lt;이미지&gt; &amp; 자료/u);
  assert.doesNotMatch(svg, /unlinked-image|<이미지>/u);
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry(result.markdown, result.assetImageRegistry), canonical);
});

test("canonical export preserves unchanged leading hashtag and escaped literal paragraph lines", () => {
  const original = "문서\n\n#인수/하위 #인수\n\n\\#리터럴\n\n#동일\n\n\\#동일\n\n끝";
  const exported = "문서\n\n\\#인수/하위 #인수\n\n\\#리터럴\n\n\\#동일\n\n\\#동일\n\n끝에 추가";
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry(exported, [], original), original.replace(/끝$/u, "끝에 추가"));
  const code = "문서\n\n#인수\n\n```text\n\\#인수\n```\n\n끝";
  const codeExport = "문서\n\n\\#인수\n\n```text\n\\#인수\n```\n\n끝에 추가";
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry(codeExport, [], code), code.replace(/끝$/u, "끝에 추가"));
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry("\\#명시적 리터럴", [], "\\#명시적 리터럴"), "\\#명시적 리터럴");
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry("\\#새 입력", [], "이전 본문"), "\\#새 입력");
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry("\\#동일\n\n\\#동일", [], "#동일"), "\\#동일\n\n\\#동일");
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry("\\#인수\n다른 줄 변경", [], "#인수\n이전 줄"), "\\#인수\n다른 줄 변경");
});

test("editing another paragraph preserves the callout marker without converting escaped quotes", () => {
  const note = "> [!NOTE]\n> 원문 폴백 검증";
  const escaped = "> \\[!NOTE]\n> 원문 폴백 검증";
  const original = `일반 문단\n\n${note}\n\n${escaped}`;
  const exported = `일반 문단 편집\n\n${escaped}\n\n${escaped}`;
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry(exported, [], original), `일반 문단 편집\n\n${note}\n\n${escaped}`);
  const changed = "> \\[!NOTE]\n> 새 문구";
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry(changed, [], note), changed);
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry(`${escaped}\n\n${escaped}`, [], note), `${escaped}\n\n${escaped}`);
  const fenced = `\x60\x60\x60text\n${escaped}\n\x60\x60\x60`;
  assert.equal(restoreCabinetMarkdownSyntaxWithRegistry(fenced, [], note), fenced);
});

test("Milkdown Cabinet syntax contract restores registry-backed images without exposing asset identity", () => {
  const canonical = "# 문서\n\n![[asset:asset-image|첨부 이미지]]";
  const result = presentCabinetMarkdownForEditorWithRegistry(canonical, {
    resolveAssetPreviewDataUrl() {
      return "data:image/png;base64,AA==";
    },
  });

  assert.equal(result.markdown, "# 문서\n\n![첨부 이미지](data:image/png;base64,AA==)");
  assert.doesNotMatch(result.markdown, /asset-image|cabinet-asset/u);
  assert.equal(
    restoreCabinetMarkdownSyntaxWithRegistry(result.markdown, result.assetImageRegistry),
    canonical,
  );
});

test("Milkdown Cabinet syntax contract hides asset IDs from general UI while preserving Markdown identity", () => {
  const source = "첨부: ![[asset:asset-secret-123|설계 파일]]";
  const presentation = createMilkdownCabinetSyntaxPresentation({
    source,
    resolveDocumentLabel() {
      return { state: "Missing", label: "찾을 수 없는 문서" };
    },
    resolveAssetLabel(assetId) {
      assert.equal(assetId, "asset-secret-123");
      return { state: "Resolved", label: "설계 파일" };
    },
  });

  assert.equal(presentation.tokens.length, 1);
  assert.equal(presentation.tokens[0].kind, "asset_reference");
  assert.equal(presentation.tokens[0].displayLabel, "설계 파일");
  assert.equal(presentation.tokens[0].sourceText, "![[asset:asset-secret-123|설계 파일]]");
  assert.equal(serializeMilkdownCabinetSyntaxToken(presentation.tokens[0]), "![[asset:asset-secret-123|설계 파일]]");
  assert.doesNotMatch(presentation.tokens[0].userFacingMarkup, /asset-secret-123|\.md\b|\/Users\//u);
});

test("Milkdown Cabinet syntax contract routes unsafe source to explicit source edit fallback", () => {
  const source = "> [!NOTE]\n> 참고\n\n<div>raw</div>";
  const presentation = createMilkdownCabinetSyntaxPresentation({
    source,
    resolveDocumentLabel() {
      return { state: "Missing", label: "찾을 수 없는 문서" };
    },
    resolveAssetLabel() {
      return { state: "Missing", label: "찾을 수 없는 첨부" };
    },
  });

  assert.deepEqual(presentation.fallbacks.map((fallback) => fallback.reason), ["callout", "raw_html"]);
  assert.equal(presentation.fallbacks[0].action, "OpenSourceEditor");
  assert.equal(presentation.fallbacks[1].action, "OpenSourceEditor");
  assert.doesNotMatch(presentation.fallbacks.map((fallback) => fallback.userFacingMarkup).join("\n"), /\[!NOTE\]|<div>|raw/u);
});

test("Milkdown Cabinet syntax contract routes code and blockquote blocks to safe source fallbacks", () => {
  const source = [
    "```rust",
    "fn privateImplementation() {}",
    "```",
    "",
    "> ordinary quotation text",
  ].join("\n");
  const presentation = createMilkdownCabinetSyntaxPresentation({
    source,
    resolveDocumentLabel() {
      return { state: "Missing", label: "찾을 수 없는 문서" };
    },
    resolveAssetLabel() {
      return { state: "Missing", label: "찾을 수 없는 첨부" };
    },
  });

  assert.deepEqual(presentation.fallbacks.map((fallback) => fallback.reason), ["code_block", "blockquote"]);
  assert.doesNotMatch(presentation.fallbacks.map((fallback) => fallback.userFacingMarkup).join("\n"), /privateImplementation|ordinary quotation/u);
});

test("Milkdown Cabinet syntax contract has no hidden configuration logging or external I/O", async () => {
  const source = await readFile(new URL("../src/milkdown_cabinet_syntax_contract.ts", import.meta.url), "utf8");

  assert.doesNotMatch(source, /process\.env|getRuntimeConfig|localStorage|fetch\(|invoke\(|fs\.|readFile|writeFile/u);
  assert.doesNotMatch(source, /console\.(log|debug|info|warn|error)/u);
  assert.doesNotMatch(source, /@tauri|@milkdown\/core|@milkdown\/prose/u);
});
