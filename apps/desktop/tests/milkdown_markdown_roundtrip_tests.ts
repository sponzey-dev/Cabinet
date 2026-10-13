import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import {
  classifyMilkdownRoundTripSyntax,
  runMilkdownMarkdownRoundTrip,
} from "./support/milkdown_roundtrip_support.ts";

test("Milkdown round-trip preserves Cabinet core CommonMark and GFM fixtures semantically", async () => {
  const fixtures = [
    "# 첫번째 문서\n\n본문입니다.",
    "- [ ] 정리 필요\n- [x] 정리 완료",
    "| 항목 | 상태 |\n| :--- | ---: |\n| 표 | 정상 |",
  ];

  for (const fixture of fixtures) {
    const result = await runMilkdownMarkdownRoundTrip(fixture);
    assert.equal(result.status, "Supported", result.reason ?? fixture);
    assert.equal(result.semanticMarkdown, result.semanticRoundTripMarkdown, fixture);
  }
});

test("Milkdown round-trip keeps first physical line title source visible", async () => {
  const result = await runMilkdownMarkdownRoundTrip("첫번째 문서\n\n본문");

  assert.equal(result.status, "Supported");
  assert.equal(result.exportedMarkdown.split(/\r?\n/u)[0], "첫번째 문서");
});

test("Milkdown round-trip policy classifies Cabinet-specific syntax before custom plugins exist", () => {
  assert.deepEqual(classifyMilkdownRoundTripSyntax("[[Target Document]]"), {
    status: "RequiresCabinetPlugin",
    reason: "wikilink",
  });
  assert.deepEqual(classifyMilkdownRoundTripSyntax("![[asset:asset-1|Design]]"), {
    status: "RequiresCabinetPlugin",
    reason: "asset_reference",
  });
  assert.deepEqual(classifyMilkdownRoundTripSyntax("> [!NOTE]\n> 참고 문장"), {
    status: "RequiresSourceFallback",
    reason: "callout",
  });
});

test("Milkdown round-trip routes code and ordinary quote blocks to exact source fallback", async () => {
  for (const [source, reason] of [
    ["```rust\nfn main() {}\n```", "code_block"],
    ["> private quotation\n> second line", "blockquote"],
  ] as const) {
    const result = await runMilkdownMarkdownRoundTrip(source);
    assert.equal(result.status, "RequiresSourceFallback");
    assert.equal(result.reason, reason);
    assert.equal(result.exportedMarkdown, source);
  }
});

test("Milkdown round-trip policy sends raw HTML to source fallback instead of safe save", () => {
  assert.deepEqual(classifyMilkdownRoundTripSyntax("<script>alert(1)</script>"), {
    status: "RequiresSourceFallback",
    reason: "raw_html",
  });
});

test("Milkdown round-trip helper does not read environment or log document content", async () => {
  const source = await readFile(new URL("./support/milkdown_roundtrip_support.ts", import.meta.url), "utf8");

  assert.doesNotMatch(source, /process\.env|getRuntimeConfig|localStorage|window\.__set/);
  assert.doesNotMatch(source, /console\.(log|debug|info|warn|error)/);
});
