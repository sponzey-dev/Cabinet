# 작업 028: Capture backup·restore 호환성 증거
Status: Completed

## 목표와 범위
- [x] capture Inbox metadata가 clean backup/restore와 restart 뒤 보존됨을 검증한다.
- [x] old backup/workspace가 migration 없이 일반 문서로 안전하게 열림을 검증한다.
- 제외: package accessibility·OS shortcut final evidence.

## 방법 선택
- 현재 순간: backup schema가 capture metadata를 분류하지만 P2 end-to-end restoration evidence가 부족하다.
- 대상 언어·실행 단위: Rust local backup/restore adapter and usecase tests.
- 지배적 위험: canonical Markdown과 Inbox metadata를 혼동하거나 old backup을 Inbox로 오분류하는 것.
- 선택한 방법론·패턴: TDD, versioned backup compatibility fixtures.
- 검증 근거·종료 기준: current capture metadata round-trip와 schema-1 no-classification fixture tests pass.

## 검증
- [x] RED: schema-1 fixture removes capture metadata classification before validation/restore.
- [x] GREEN: current-schema package/restart and restore fixtures pass.
- [x] REFACTOR: capture Inbox metadata is authoritative backup data while draft remains outside package classes.
- [x] DOCS: task/state synchronization completed; adapter source index already records schema-2 capture classification.
- [x] REVIEW: backup tests contain no temporary draft class or public raw locator output.

## 결과
- 변경: existing schema-2 capture metadata round-trip and schema-1 compatibility evidence was revalidated; no production change was required.
- 테스트: `cargo test -p cabinet-adapters --test durable_backup_package_store_tests --locked` -> PASS (11); `cargo test -p cabinet-adapters --test local_backup_restore_store_tests --locked` -> PASS (12)
- 문서: `apps/desktop/src/source.md`, task/state synchronization completed.
- 위험/다음: package and accessibility release evidence follows.
