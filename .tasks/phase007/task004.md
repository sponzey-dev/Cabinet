# 작업 004: 전역 Graph snapshot과 독립 cursor 계약
Status: Completed

## 목표와 범위
- [x] current document catalog와 relation projection catalog의 cursor·exhaustion을 독립적으로 표현한다.
- [x] 동일 source revision을 검증하기 전 complete를 반환하지 않는 pure session transition을 정의한다.
- 제외: filesystem/DB adapter, Tauri transport, desktop controller, UI refresh

## 선행 결과
- Phase 1 공통 viewer 계약과 safe presentation 경계를 완료했다.
- Phase 2는 relation 없는 current document까지 포함하는 authoritative global graph가 목표다.

## 검증
- [x] RED: 한 catalog만 exhausted, revision mismatch, 양쪽 완료 판정 테스트의 예상 실패 확인
- [x] GREEN: usecase 가까이 snapshot/cursor/session 계약과 pure transition 최소 구현
- [x] REFACTOR: domain/usecase 계약이 DB, filesystem, UI 타입을 import하지 않는지 확인
- [x] DOCS: Not required - 외부 동작을 아직 변경하지 않음
- [x] REVIEW: incomplete/revision conflict가 complete로 승격되지 않고 내부 cursor가 표시 모델에 섞이지 않는지 확인

## 결과
- 변경: `GlobalGraphSession`이 document/relation cursor, exhaustion과 source revision을 독립 관리하도록 추가했다.
- 테스트: unresolved import RED 확인 후 session 4개와 기존 global graph 9개 통과
- 문서: Not required
- 위험/다음: 기존 reader는 atomic snapshot을 제공하지 않는다. 다음 작업에서 snapshot port만 먼저 정의한다.
