# 작업 038: Knowledge Consumer Coverage Audit
Status: Completed

## 목표와 범위
- [x] Definition of Done의 common knowledge consumer coverage를 UI, REST, MCP, LLM retrieval별 실제 adapter/usecase evidence로 분류한다.
- [x] evidence가 없는 consumer를 구현 task로 분리하고, 현재 contract-only scope와 production completion을 구분한다.
- 제외: UI rewrite, LLM provider call, listener and shared deployment.

## 방법 선택
- 현재 순간: REST/MCP mapper evidence is present, but current search output does not prove UI and LLM retrieval consume the same v2 contract.
- 대상 언어·실행 단위: targeted source/test audit.
- 지배적 위험: P0 completion is claimed from protocol mappers while required consumer parity lacks implementation evidence.
- 선택한 방법론·패턴: evidence-first audit; no speculative consumer implementation in this task.
- 검증 근거·종료 기준: each consumer is marked proved, missing, or deferred with a specific source/test reference.

## 검증
- [x] RED: consumer coverage is not explicitly evidenced.
- [x] GREEN: audit identifies exact coverage and next implementation boundary.
- [x] REFACTOR: Not required: audit-only task.
- [x] DOCS: state and task evidence synchronized.
- [x] REVIEW: no production LLM/listener/shared claim.

## 결과
- 변경: 없음. Evidence audit only.
- 테스트: targeted symbol audit confirmed REST/MCP direct v2 usecase mapping; UI and legacy retrieval do not currently reference v2 DTOs.
- 문서: state evidence 동기화 완료.
- 위험/다음: P0 needs a transport-neutral v2-to-retrieval mapping contract; desktop UI remains on legacy search until a separately scoped migration task.
