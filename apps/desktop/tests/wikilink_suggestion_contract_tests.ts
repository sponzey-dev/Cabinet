import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";
import test from "node:test";

import {
  findActiveWikilinkQuery,
  rankDocumentLinkSuggestions,
  type DocumentLinkSuggestionSource,
} from "../src/wikilink_suggestion_contract.ts";

test("active wikilink query detects unfinished normal text and normalizes Korean Unicode", () => {
  const decomposed = "캐";
  const source = `본문 [[${decomposed}`;
  assert.deepEqual(findActiveWikilinkQuery({ source, cursor: source.length }), {
    from: 3,
    to: source.length,
    rawQuery: decomposed,
    normalizedQuery: "캐",
  });
  assert.deepEqual(findActiveWikilinkQuery({ source: "[[", cursor: 2 }), {
    from: 0,
    to: 2,
    rawQuery: "",
    normalizedQuery: "",
  });
});

test("active wikilink query rejects asset escaped completed code and read-only contexts", () => {
  const rejected = [
    { source: "![[asset", cursor: 8 },
    { source: "\\[[문서", cursor: 5 },
    { source: "[[완성]]", cursor: 4 },
    { source: "`[[인라인`", cursor: 7 },
    { source: "```\n[[코드", cursor: 9 },
    { source: "본문\n[[다음", cursor: 3 },
  ];
  for (const input of rejected) {
    assert.equal(findActiveWikilinkQuery(input), undefined, input.source);
  }
  assert.equal(findActiveWikilinkQuery({ source: "[[문서", cursor: 4, readOnly: true }), undefined);
});

test("document suggestions rank exact prefix token-prefix and substring with a stable eight item cap", () => {
  const sources: DocumentLinkSuggestionSource[] = [
    { documentHandle: "doc-1", title: "Cabinet 제품 지도" },
    { documentHandle: "doc-2", title: "제품 Cabinet 기록" },
    { documentHandle: "doc-3", title: "내 Cabinet 제품" },
    { documentHandle: "doc-4", title: "Cabinet" },
    ...Array.from({ length: 8 }, (_, index) => ({
      documentHandle: `extra-${index}`,
      title: `Cabinet 부록 ${index}`,
    })),
  ];

  const ranked = rankDocumentLinkSuggestions(sources, "cabinet");

  assert.equal(ranked.length, 8);
  assert.deepEqual(ranked.slice(0, 4).map((candidate) => candidate.title), [
    "Cabinet",
    "Cabinet 제품 지도",
    "Cabinet 부록 0",
    "Cabinet 부록 1",
  ]);
  assert.ok(ranked.every((candidate) => candidate.availability === "Selectable"));
  assert.equal(ranked[0]?.insertionText, "[[Cabinet]]");
});

test("document suggestions match NFC-equivalent Korean titles and keep empty query input order", () => {
  const sources: DocumentLinkSuggestionSource[] = [
    { documentHandle: "doc-a", title: "캐비닛 설계" },
    { documentHandle: "doc-b", title: "프로젝트 기록" },
  ];
  assert.deepEqual(
    rankDocumentLinkSuggestions(sources, "캐").map((candidate) => candidate.title),
    ["캐비닛 설계"],
  );
  assert.deepEqual(
    rankDocumentLinkSuggestions(sources, "").map((candidate) => candidate.title),
    ["캐비닛 설계", "프로젝트 기록"],
  );
});

test("duplicate or unsafe user-facing targets are ambiguous and never expose path-like context", () => {
  const duplicates: DocumentLinkSuggestionSource[] = [
    { documentHandle: "doc-1", title: "동일 제목", contextLabel: "프로젝트 › 기획" },
    { documentHandle: "doc-2", title: "동일 제목", contextLabel: "읽을거리" },
    { documentHandle: "doc-secret", title: "doc-secret", contextLabel: "notes/private.md" },
  ];

  const ranked = rankDocumentLinkSuggestions(duplicates, "");

  assert.deepEqual(ranked.map((candidate) => candidate.availability), [
    "Ambiguous",
    "Ambiguous",
    "Ambiguous",
  ]);
  assert.ok(ranked.every((candidate) => candidate.insertionText === undefined));
  assert.equal(ranked[2]?.contextLabel, undefined);
  assert.doesNotMatch(JSON.stringify(ranked.map(({ documentHandle: _handle, ...visible }) => visible)), /notes|private\.md/);
});

test("active query detection plus ranking stays below p95 100ms for 10000 titles", () => {
  const sources = Array.from({ length: 10_000 }, (_, index) => ({
    documentHandle: `doc-${index}`,
    title: `Cabinet 기준 문서 ${index.toString().padStart(5, "0")}`,
  }));
  const source = "본문 [[cabinet";
  const samples: number[] = [];
  for (let iteration = 0; iteration < 40; iteration += 1) {
    const started = performance.now();
    const active = findActiveWikilinkQuery({ source, cursor: source.length });
    assert.ok(active);
    const candidates = rankDocumentLinkSuggestions(
      sources,
      active.normalizedQuery,
      8,
    );
    assert.equal(candidates.length, 8);
    samples.push(performance.now() - started);
  }
  samples.sort((left, right) => left - right);
  const p50 = samples[Math.ceil(samples.length * 0.5) - 1] ?? Infinity;
  const p95 = samples[Math.ceil(samples.length * 0.95) - 1] ?? Infinity;
  console.log(
    `wikilink_suggestion_titles=10000 samples=${samples.length} p50_ms=${p50.toFixed(3)} p95_ms=${p95.toFixed(3)}`,
  );
  assert.ok(p95 <= 100, `wikilink suggestion p95=${p95.toFixed(3)}ms`);
});
