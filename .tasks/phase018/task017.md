# 작업 017: Local/Global Graph의 canonical 태그 metadata
Status: Completed

## 목표와 범위
- [x] Rust Markdown parser extracts only canonical Markdown tags, lowercases and deduplicates in source order, with 64-tag and 96-Unicode-character bounds.
- [x] Fenced/inline code, Markdown link content and numeric-only tag values are excluded.
- [x] Local and Global Graph runtime resolve tag metadata from the same current document Markdown source, not UI, identity, path, or stale projection metadata.
- 제외: safe visual/group query and tag-node preference presentation (follow-up task), package/GUI acceptance.

## 방법 선택
- 현재 순간: parser policy is indexed in `crates/cabinet-adapters/src/source.md`; both `graph_node_dto` and Global graph mapping parse canonical current `record.body()` through `LocalMarkdownParser`. Parser and runtime suites include bounds and current-source tag assertions.
- 대상 언어·실행 단위: Rust parser adapter and Local/Global Graph native runtime integration tests over isolated synthetic documents.
- 지배적 위험: tags inferred from rendered DOM, path or stale Graph projection rather than canonical current Markdown; unbounded/malformed tags crossing IPC.
- 선택한 방법론·패턴: inspect shared parser and each current read boundary, run parser and both native Graph runtime suites, change code only if outputs diverge or violate bounds.
- 검증 근거·종료 기준: parser enforces normalization/dedupe/order/bounds/exclusions; each Graph runtime returns only the safe tags parsed from current Markdown; no tag source from identity/path/projection.

## 검증
- [x] BASELINE: inspected parser extraction and both runtimes' `record.body()` mapping; source indexes remain accurate.
- [x] GREEN: canonical parser suite — 6/6 PASS.
- [x] GREEN: Local Graph native runtime suite — 5/5 PASS.
- [x] GREEN: Global Graph native runtime suite — 7/7 PASS.
- [x] REFACTOR: Not required; both Graph routes use the shared current-source parser and contracts pass.
- [x] DOCS: no product/source index changes needed for unchanged behavior.
- [x] REVIEW: synthetic fixtures only; targeted `git diff --check` PASS.

## 결과
- 변경: no production source changes; Rust parser bounds/exclusions and Local/Global current-body tag mapping passed.
- 테스트: parser 6/6, Local runtime 5/5, Global runtime 7/7 (18/18 total).
- 문서: no source or product docs changed; source index already described canonical parser and current-body Graph mapping.
- 위험/다음: the focused fixtures establish source-contract parity, not a fresh package receipt. Next verify visual/group query reuse, malformed-query fail-closed behavior, and opt-in presentation-only tag nodes/preferences.
