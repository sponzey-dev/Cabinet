# 작업 045: P1 Unicode bounded-snippet contract
Status: Completed

## 목표와 범위
- [x] selected v2 document snippet이 한글·Unicode matching context에서 Unicode scalar 경계를 보존하고 bound를 넘지 않는지 검증한다.
- [x] Markdown link syntax와 path-like text가 snippet에 원문 그대로 노출되지 않도록 plain-text normalization을 보강한다.
- 제외: query parser 변경, raw Markdown editor, asset byte extraction.

## 방법 선택
- 현재 순간: task042 adds a bounded document context but only validates ASCII heading/path exclusion; P1 requires Korean/Unicode safe snippets.
- 대상 언어·실행 단위: FTS5 knowledge-result adapter and focused Unicode result tests.
- 지배적 위험: char truncation or lightweight Markdown cleanup corrupts Unicode or presents link syntax/path-like metadata.
- 선택한 방법론·패턴: RED Korean/emoji oversized context with Markdown link; GREEN bounded scalar-safe text normalization from indexed body only.
- 검증 근거·종료 기준: result contains Korean query/context, has no Markdown link delimiters or private path, ends within bound without invalid UTF-8, and full FTS suite passes.

## 검증
- [x] RED: a long emoji prefix caused the former prefix-only bound to exclude the Korean matching link label from the snippet.
- [x] GREEN: adapter-local formatter retains link label, removes target/path, centers a scalar-safe bounded window on the normalized query, and preserves Korean context within 240 scalars.
- [x] REFACTOR: formatter remains pure and adapter-local; no canonical read or public highlight type was added.
- [x] DOCS: platform source index, task/state updated.
- [x] REVIEW: focused fixture and existing safe-result coverage preserve asset metadata-only snippet and opaque resources.

## 결과
- 변경: document snippet normalization now preserves Unicode matching context and discards Markdown link targets.
- 테스트: RED failed; `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (23); target `git diff --check` -> PASS.
- 문서: `crates/cabinet-platform/src/source.md`, task/state updated.
- 위험/다음: P1 candidate selection remains fail-closed in task044 until owner license decision and derived hard-gate contract exist.
