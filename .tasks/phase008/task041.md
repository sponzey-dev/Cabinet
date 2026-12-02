# 작업 041: Local V2 Knowledge Search Projection Adapter Contract
Status: Completed

## 목표와 범위
- [x] macOS local current document projection을 `KnowledgeSearchPort`로 제공하는 최소 adapter 계약을 TDD로 정의·구현한다.
- [x] opaque resource/citation/revision과 cursor를 durable local projection에서 안전하게 생성하고, trusted local access context에서 후보 선택 시점에 fail-closed scope를 적용한다.
- [x] v2 adapter boundary가 legacy `document_id`/`path`를 public search result로 다시 노출하지 않도록 한다. Desktop command DTO 채택은 별도 task로 분리한다.
- 제외: React redesign, legacy command 제거, search-engine 교체, current/read resolver UI, Tauri listener, shared server/identity.

## 방법 선택
- 현재 순간: UI는 legacy `SearchDocumentsUsecase`와 path-bearing DTO를 소비하지만 v2 `KnowledgeSearchPort`는 implementation이 없다.
- 대상 언어·실행 단위: Rust adapters/usecases와 desktop composition contract tests.
- 지배적 위험: opaque handle을 내부 ID로 단순 포맷팅하거나, access check 뒤 memory post-filter를 수행하거나, UI migration을 이유로 working macOS command를 깨뜨리는 것.
- 선택한 방법론·패턴: current-projection adapter plus explicit opaque-reference mapping port; legacy command는 characterization coverage가 유지되는 동안 병행한다.
- 검증 근거·종료 기준: focused RED/GREEN tests prove current-only selection, no raw locator in v2 output, cursor/revision consistency, scope denial before backend I/O, and existing desktop search behavior remains covered.

## 검증
- [x] RED: local v2 adapter contract tests
- [x] GREEN: adapter tests
- [x] REFACTOR: source index and boundary names
- [x] DOCS: state/task/source.md synchronized
- [x] REVIEW: no listener/shared-server/release scope expansion

## 결과
- 변경: `DurableLocalSearchIndex`가 `KnowledgeSearchPort`를 구현한다. 결과는 SHA-256 기반 opaque resource/citation, current projection digest revision, revision-bound cursor를 사용한다.
- 테스트: `cargo test -p cabinet-adapters --test durable_local_knowledge_search_tests --locked --offline` -> PASS (4); legacy durable index regression -> PASS (3); `cargo fmt`, `git diff --check` -> PASS.
- 문서: adapters source index를 갱신했다.
- 위험/다음: legacy desktop command는 raw path/ID DTO를 계속 사용한다. task042에서 v2-safe desktop command mapper를 additive하게 구성하고 legacy UI flow는 characterization test 아래 유지한다.
