# 작업 015: Local capture metadata cleanup adapter
Status: Completed

## 목표와 범위
- [x] `LocalCaptureNoteStore`가 capture metadata delete port를 idempotent하게 구현한다.
- [x] missing/success/restart/corruption failure를 adapter integration test로 검증한다.
- 제외: legacy `DeleteDocumentUsecase` API 변경과 durable delete-operation coordinator는 별도 Tidy First/contract task가 필요하다.

## 방법 선택
- 현재 순간: cleanup usecase contract는 있으나 local storage adapter가 cleanup을 실행할 수 없다.
- 대상 언어·실행 단위: Rust `cabinet-adapters` temporary-directory integration test.
- 지배적 위험: missing capture metadata를 error로 바꾸거나 corrupted metadata를 삭제해 증거를 잃는 것.
- 선택한 방법론·패턴: exact metadata record path only; missing is no-op, malformed record is fail-closed, delete only follows schema readback.
- 검증 근거·종료 기준: delete/retry/restart/corruption tests가 typed result를 증명한다.

## 검증
- [x] RED: deletion trait implementation 부재를 integration test로 확인한다.
- [x] GREEN: exact-path cleanup과 focused tests를 통과시킨다.
- [x] REFACTOR: local store read/schema error mapping을 재사용한다.
- [x] DOCS: adapter source index와 task result를 동기화한다.
- [x] REVIEW: history/current document/asset storage를 읽거나 변경하지 않는다.

## 결과
- 변경: exact metadata path readback 뒤에만 삭제하며, missing은 idempotent no-op, corrupt/read failure는 typed failure로 반환한다.
- 테스트: RED method-missing 확인 후 `cargo test -p cabinet-adapters --test local_capture_note_store_tests --locked --offline` -> PASS (6)
- 문서: adapters source.md 동기화 완료.
- 위험/다음: existing current deletion API의 expected-version/recovery coordinator는 독립 contract task로 다룬다.
