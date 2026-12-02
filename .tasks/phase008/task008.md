# 작업 008: Read Current Knowledge Contract
Status: Completed

## 목표와 범위
- [x] opaque resource handle과 trusted context를 받는 current-only read port/usecase DTO를 정의한다.
- [x] denied/not-found, stale projection과 raw storage path/version leakage를 fail-closed로 고정한다.
- 제외: document editor UI, history read, asset bytes, REST/MCP serializer와 production storage adapter.

## 방법 선택
- 현재 순간: legacy accessible document query returns current record with storage-oriented fields; v2 safe read contract가 없다.
- 대상 언어·실행 단위: Rust, ports/usecases additive v2 contract and focused fake-port test.
- 지배적 위험: current/history boundary를 섞거나 opaque public handle를 raw document/storage id로 되돌리는 것.
- 선택한 방법론·패턴: TDD, trusted access + opaque handle + safe current document DTO.
- 검증 근거·종료 기준: contract test가 access/not-found/stale mapping과 safe result fields를 증명한다.

## 검증
- [x] RED: v2 current read port/usecase tests가 missing modules로 실패했다.
- [x] GREEN: port/usecase values와 focused tests를 통과시켰다.
- [x] REFACTOR: legacy accessible/current queries를 유지하고 v2 module을 병행했다.
- [x] DOCS: affected source index와 public declaration 문서를 동기화했다.
- [x] REVIEW: current/history, raw locator, transport/framework import와 log privacy를 확인했다.

## 결과
- 변경: trusted current read port/usecase and focused contract tests.
- 테스트: `cargo test -p cabinet-ports --test knowledge_read_contract_tests --locked --offline` -> PASS (2); `cargo test -p cabinet-usecases --test read_current_knowledge_tests --locked --offline` -> PASS (2); legacy current test -> PASS (4).
- 문서: ports/usecases source index와 declaration docs 완료.
- 위험/다음: ListRelatedKnowledge v2 boundary와 production adapter는 후속 task로 분리한다.
