# 작업 045: Durable Opaque Knowledge Reference Catalog
Status: Completed

## 목표와 범위
- [x] local search projection upsert/delete와 함께 갱신되는 durable opaque resource-to-current-document catalog를 만든다.
- [x] catalog lookup은 workspace-scoped opaque resource만 받아 internal document identity를 adapter 내부로 한정하고 deleted/stale entries를 fail-closed 처리한다.
- [x] v2 search resource generation을 catalog identity와 일치시킨다.
- 제외: read/related port 구현, UI navigation, raw ID public serialization, P1 search engine.

## 방법 선택
- 현재 순간: deterministic search handle은 one-way digest라 local read/related usecase가 current document identity를 찾을 수 없다.
- 대상 언어·실행 단위: Rust durable local projection adapter and contract tests.
- 지배적 위험: public handle에 ID를 인코딩하거나 query-time full scan으로 역해석하거나 search/index updates와 catalog를 분리해 stale lookup을 만드는 것.
- 선택한 방법론·패턴: write-side projection companion catalog, atomic file persistence, opaque lookup hidden behind adapter boundary.
- 검증 근거·종료 기준: upsert resolves only same workspace; delete removes resolution; persisted restart works; no stored path/body/version or public raw ID output.

## 검증
- [x] RED: catalog lifecycle contract tests
- [x] GREEN: durable catalog and search projection integration
- [x] REFACTOR: source index/documentation
- [x] DOCS: state/task synchronized
- [x] REVIEW: no locator leak or query-time whole-corpus lookup

## 결과
- 변경: `DurableLocalSearchIndex`가 atomic index replacement 뒤 `knowledge-references` companion projection을 갱신하고 workspace-scoped opaque handle을 internal `DocumentId`로 resolve한다. v2 search는 catalog/index mismatch를 `IndexStale`로 fail-closed한다.
- 테스트: catalog lifecycle/restart -> PASS (2); v2 local search -> PASS (4); legacy durable search regression -> PASS (3); `cargo fmt`, `git diff --check` -> PASS.
- 문서: adapters source index를 갱신했다.
- 위험/다음: catalog identity is internal adapter data only. task046에서 it is consumed by a local `KnowledgeReadPort`; no raw ID is exposed by its output.
