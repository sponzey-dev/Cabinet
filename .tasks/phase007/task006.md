# 작업 006: Authoritative Global Graph page usecase
Status: Completed

## 목표와 범위
- [x] 첫 요청에서 snapshot을 열고 document/relation page를 독립 cursor로 읽는 유스케이스를 추가한다.
- [x] 양쪽 catalog exhaustion과 snapshot verify가 끝난 경우에만 complete를 반환한다.
- [x] relation 없는 current document와 projection node/edge를 stable identity로 합성한다.
- 제외: durable snapshot adapter, cursor 문자열 직렬화, Tauri/desktop UI 교체

## 선행 결과
- Task 004는 독립 cursor/revision session을, Task 005는 atomic snapshot port를 제공한다.
- 기존 usecase는 유지해 현재 runtime 회귀를 차단하고 새 경로를 병행 구현한다.

## 검증
- [x] RED: 서로 다른 cursor 진행, 한쪽 조기 exhaustion, expired snapshot, stable dedup 테스트의 예상 실패 확인
- [x] GREEN: 명시적 input/output/continuation을 가진 새 usecase 최소 구현
- [x] REFACTOR: usecase가 snapshot port와 current-version port에만 의존하고 I/O를 직접 수행하지 않는지 확인
- [x] DOCS: Not required - runtime wiring 전 내부 계약만 추가
- [x] REVIEW: incomplete/expired/capacity를 성공 complete로 표시하지 않는지 확인

## 결과
- 변경: snapshot/session을 조합한 새 paged usecase와 explicit continuation/output/error 계약을 추가했다.
- 테스트: missing module RED와 attachment filter RED 확인 후 신규 4개 및 기존 관련 13개 통과
- 문서: Not required
- 위험/다음: 기존 runtime은 아직 legacy usecase를 사용한다. 다음 작업에서 local durable snapshot adapter를 구현한다.
