# Task 038. Durable Current Document Delete Boundary
Status: Completed

## 목표와 범위
- [x] current 문서를 expected version guard와 함께 durable repository에서 삭제한다.
- [x] 성공 뒤 `DocumentDeleted` projection event를 발행하고 실패 시 성공처럼 응답하지 않는다.
- 제외: UI 삭제 확인 dialog, history/asset 원본 purge, route selection 전환.

## 현재 근거
- [x] core `DeleteDocumentUsecase`는 current delete와 event 발행을 분리해 제공한다.
- [x] desktop mutation runtime은 create/update만 지원하고 delete command가 없다.
- [x] Graph refresh contract는 `DocumentDeleted` cause와 center close decision을 이미 가진다.

## 기능 단위
- [x] client command와 Tauri request/response가 workspace/document/expected version을 검증한다.
- [x] native runtime이 current version mismatch를 write 없이 conflict로 반환한다.
- [x] 성공 event가 link/search/Graph/Home projection fanout과 worker 실행을 요청한다.

## TDD
- [x] RED: transport mapping, version conflict, not-found와 durable removal 테스트를 실패시킨다.
- [x] GREEN: existing usecase/repository/event sink를 조합한 최소 command를 구현한다.
- [x] REFACTOR: create/update/delete가 같은 mutation response와 error privacy를 사용한다.

## 아키텍처와 정책
- [x] delete decision은 usecase, filesystem I/O는 repository/pointer adapter에만 둔다.
- [x] history와 공유 asset 원본은 이번 current delete에서 제거하지 않는다.
- [x] path, body, version identity를 사용자 error/log에 노출하지 않는다.
- [x] durable mutation과 fan-out 검증 전 성공 응답을 반환하지 않는다.

## 검증
- [x] usecase, native runtime과 TS transport 테스트가 통과한다.
- [x] 재시작 readback에서 current 문서가 사라지고 delete projection work가 성공한다.
- [x] fan-out 실패는 recovery-required로 표시되고 같은 요청 재시도로 정리를 완료한다.

## 결과
- 변경: guarded `delete_document` client/Tauri command, deletion-only pointer port, current projection/pointer 정리와 `DocumentDeleted` fan-out을 연결했다. current query는 projection 없는 문서를 stale pointer로 되살리지 않는다.
- 테스트: pointer 5/5, native mutation 9/9, TS transport/client 12/12, projection/delete usecase 11/11 통과.
- 문서: `PROJECT.md`, `README.md`, `AGENTS.md`, `.tasks/plan.md`에 current 삭제·history 보존·복구 계약을 동기화했다.
- 위험/다음: 삭제 확인 UI, 열린 문서 selection 전환과 Global/Local/Home refresh orchestration은 Task 039에서 연결한다.
