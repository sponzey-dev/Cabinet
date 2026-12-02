import assert from "node:assert/strict";
import test from "node:test";

import { filterGraphDisplayNodes, presentGraphNodes } from "../src/graph_display_presenter.ts";

test("graph presenter distinguishes a named unresolved target from its raw identity without losing the name", () => {
  const presented = presentGraphNodes([
    { id: "인수", kind: "unresolved_link", label: "인수", availability: "missing", canNavigate: false },
    { id: "없는 문서", kind: "unresolved_link", label: "없는 문서", availability: "missing", canNavigate: false },
    { id: "opaque-link-key", kind: "unresolved_link", label: "안전한 대상 이름", availability: "missing", canNavigate: false },
  ]);
  assert.deepEqual(presented.map(node => [node.identity, node.label, node.canNavigate]), [
    ["인수", "미해결 링크: 인수", false],
    ["없는 문서", "미해결 링크: 없는 문서", false],
    ["opaque-link-key", "안전한 대상 이름", false],
  ]);
});

test("graph presenter uses resolved titles and never falls back to node identity", () => {
  const nodes = [
    { id: "doc-secret-1", kind: "document" as const, label: "설계 문서", breadcrumbLabel: "프로젝트 / 설계", availability: "available" as const, canNavigate: true, tags: ["cabinet", "지식/설계"], createdAtEpochMs: 1_784_064_000_000 },
    { id: "doc-secret-missing", kind: "document" as const, label: "찾을 수 없는 문서", breadcrumbLabel: "", availability: "missing" as const, canNavigate: false, tags: [] },
    { id: "asset-secret", kind: "attachment" as const, label: "첨부 파일", breadcrumbLabel: "", availability: "missing" as const, canNavigate: false, tags: [] },
    { id: "link-secret", kind: "unresolved_link" as const, label: "미해결 링크", breadcrumbLabel: "", availability: "missing" as const, canNavigate: false, tags: [] },
  ];
  const presented = presentGraphNodes(nodes);
  assert.deepEqual(presented.map((item) => [item.label, item.kindLabel, item.state]), [
    ["설계 문서", "문서", "resolved"],
    ["찾을 수 없는 문서", "문서", "missing"],
    ["첨부 파일", "첨부 파일", "missing"],
    ["미해결 링크", "미해결 링크", "missing"],
  ]);
  assert.deepEqual(presented[0]?.tags, ["cabinet", "지식/설계"]);
  assert.equal(presented[0]?.createdAtEpochMs, 1_784_064_000_000);
  const visible = presented.map((item) => `${item.label} ${item.breadcrumbLabel} ${item.kindLabel}`).join(" ");
  for (const node of nodes) assert.equal(visible.includes(node.id), false);
});

test("graph filter matches title and breadcrumb but not internal identity", () => {
  const nodes = presentGraphNodes([{ id: "opaque-secret", kind: "document", label: "로컬 저장소 설계", breadcrumbLabel: "아키텍처 / 저장소", availability: "available", canNavigate: true, tags: ["cabinet"] }]);
  assert.equal(filterGraphDisplayNodes(nodes, "저장소").length, 1);
  assert.equal(filterGraphDisplayNodes(nodes, "아키텍처").length, 1);
  assert.equal(filterGraphDisplayNodes(nodes, "opaque-secret").length, 0);
});
