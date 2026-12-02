# 작업 024: Inbox completion mutation
Status: Completed

## 목표와 범위
- [x] pending Inbox item을 expected metadata revision guard로 processed 처리하는 desktop runtime/IPC를 제공한다.
- [x] stale/missing/storage failure와 idempotent repeated completion을 focused tests로 증명한다.
- 제외: document navigation identity UI, bulk actions, shared collaboration.

## 방법 선택
- 현재 순간: completion usecase와 local metadata store contract가 존재하며 Home Inbox는 pending list를 읽는다.
- 대상 언어·실행 단위: Rust desktop shell runtime and safe command response.
- 지배적 위험: user-facing transport에 document ID/revision을 노출하거나 stale write를 성공으로 보고하는 것.
- 선택한 방법론·패턴: TDD, opaque command token mapper, existing completion usecase.
- 검증 근거·종료 기준: idempotency/conflict/recovery tests pass without identity leakage.

## 검증
- [x] RED: completion runtime/command was absent.
- [x] GREEN: opaque token completion and repeat request test pass.
- [x] REFACTOR: runtime delegates mutation to `CompleteInboxItemUsecase`.
- [x] DOCS: desktop Tauri source index updated.
- [x] REVIEW: runtime maps internal document/revision only after opaque token lookup; UI transport has neither field.

## 결과
- 변경: opaque token registry, completion IPC and Home action wiring.
- 테스트: `cargo test -p cabinet-desktop-shell --test inbox_runtime_tests --locked` -> PASS (3); `cargo test -p cabinet-usecases --test complete_inbox_item_tests --locked` -> PASS (3).
- 문서: `apps/desktop/src-tauri/src/source.md`.
- 위험/다음: capture/inbox performance evidence follows.
