# 작업 046: Local V2 Current Knowledge Read Adapter
Status: Completed

## 목표와 범위
- [x] opaque catalog lookup과 local current document repository를 조합해 `KnowledgeReadPort`를 구현한다.
- [x] read scope와 workspace binding을 port에서 fail-closed 적용하고 missing/inaccessible resource를 `NotFound`로 통합한다.
- [x] title/markdown/revision only로 safe current document를 반환한다.
- 제외: related adapter, UI read screen, raw locator transport, shared identity/server.

## 방법 선택
- 현재 순간: search lifecycle now has persistent opaque resource resolution; canonical local current repository already reads by internal document identity.
- 대상 언어·실행 단위: Rust adapters plus focused port contract tests.
- 지배적 위험: adapter DTO leaking `DocumentId`/path/version or read scope only being enforced by a caller.
- 선택한 방법론·패턴: adapter-owned catalog lookup then canonical current read; no query-time corpus scan.
- 검증 근거·종료 기준: same-workspace current resource reads after restart; denied/missing map to NotFound; output has no locator; corruption maps safely.

## 검증
- [x] RED: local read adapter tests
- [x] GREEN: `KnowledgeReadPort` implementation
- [x] REFACTOR: source index/documentation
- [x] DOCS: state/task synchronized
- [x] REVIEW: no locator leak or scope bypass

## 결과
- 변경: `LocalKnowledgeReadAdapter` resolves opaque resources through the durable catalog, reads canonical current documents, and verifies title/body digest freshness before returning a safe current DTO.
- 테스트: local read safe output/scope/stale tests -> PASS (2); catalog/search regression -> PASS (6); `cargo fmt` -> PASS.
- 문서: adapters source index를 갱신했다.
- 위험/다음: related requires a matching current relation projection adapter and candidate authorization. task047에서 it is isolated from this read contract.
