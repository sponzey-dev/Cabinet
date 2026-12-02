# 작업 008: Global Graph continuation 복원 계약
Status: Completed

## 목표와 범위
- [x] continuation의 workspace/snapshot/session 상태를 직렬화 가능한 값 객체로 export한다.
- [x] cursor·exhaustion 조합과 snapshot identity를 검증하며 continuation을 복원한다.
- 제외: 문자열 codec, Tauri DTO, runtime wiring, UI

## 선행 결과
- Task 004~007에서 pure session, snapshot port/usecase와 local adapter를 완료했다.
- transport cursor를 만들기 전에 usecase 내부 상태를 유효성 검증과 함께 round-trip해야 한다.

## 검증
- [x] RED: export/restore 동등성, 잘못된 cursor/exhaustion·workspace·snapshot 값 거부 테스트의 예상 실패 확인
- [x] GREEN: immutable continuation state와 restore factory 최소 구현
- [x] REFACTOR: serde/JSON/base64와 adapter 타입이 usecase에 유입되지 않는지 확인
- [x] DOCS: Not required - 내부 continuation 계약만 추가
- [x] REVIEW: 복원된 continuation이 revision guard를 우회할 수 없는지 확인

## 결과
- 변경: validated continuation state, session resume와 export/restore factory를 추가했다.
- 테스트: missing state/restore RED 확인 후 continuation 3개, session 4개, authoritative usecase 4개 통과
- 문서: Not required
- 위험/다음: 문자열 token codec은 아직 없다. 다음 작업에서 adapter 계층에만 추가한다.
