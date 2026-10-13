# 작업 044: Local V2 Current Read and Related Composition Audit
Status: Completed

## 목표와 범위
- [x] local v2 current-read/related 포트의 production composition 유무와 opaque handle resolution 경로를 source/test evidence로 확정한다.
- [x] P0 completion에 필요한 최소 persistent opaque reference projection 계약을 분리한다.
- 제외: React read UI, server listener, shared identity/RBAC, P1 engine 교체.

## 방법 선택
- 현재 순간: durable local search는 v2 `KnowledgeSearchPort`를 구현하지만 `KnowledgeReadPort`/`KnowledgeRelatedPort`의 production implementation은 확인되지 않았고 search handle은 one-way digest다.
- 대상 언어·실행 단위: Rust adapters, local current/relation projections, desktop composition audit.
- 지배적 위험: opaque handle을 raw ID로 다시 만들거나 lookup을 full search-memory scan으로 구현하는 것.
- 선택한 방법론·패턴: characterization audit followed by a separate durable reference-catalog task.
- 검증 근거·종료 기준: exact missing implementation and durable mapping inputs are identified without falsely claiming external mapper tests as local composition proof.

## 검증
- [x] RED: local read/related composition is unproven.
- [x] GREEN: source evidence identifies bounded next contract.
- [ ] REFACTOR: Not required: audit only.
- [x] DOCS: state/task evidence synchronized.
- [x] REVIEW: no raw locator or scope bypass proposed.

## 결과
- 변경: 없음. audit만 수행했다.
- 테스트: Not run (source-characterization only).
- 문서: task045에 durable reference catalog 선행 계약을 분리했다.
- 발견: `DurableLocalSearchIndex`만 `KnowledgeSearchPort`를 구현한다. `KnowledgeReadPort`/`KnowledgeRelatedPort`는 port/usecase와 server mapper fake에서만 확인됐고 local implementation/composition은 없다. Search resource는 `(workspace, document ID)` digest라 역변환할 수 없다.
- 다음: task045에서 search projection lifecycle에 함께 갱신되는 persistent opaque reference catalog를 TDD로 추가한다. Catalog는 opaque resource를 workspace-scoped current document identity로만 resolve하며 path/version/body를 저장하거나 반환하지 않는다.
