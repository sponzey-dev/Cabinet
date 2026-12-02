# 작업 016: Capture metadata backup boundary
Status: Completed

## 목표와 범위
- [x] backup/restore flow에 capture metadata를 schema 2 authoritative companion data로 포함한다.
- [x] old schema 1 backup에 companion data가 없으면 capture classification을 비워 일반 문서를 Inbox에 자동 분류하지 않음을 TDD로 증명한다.
- 제외: archive format migration, desktop UI, native host.

## 방법 선택
- 현재 순간: capture metadata는 local durable storage에 있으나 backup package boundary에 포함되지 않는다.
- 대상 언어·실행 단위: Rust ports/usecases focused tests.
- 지배적 위험: old backup을 fail-open하지 못하거나 metadata 부재로 document content/history를 변경하는 것.
- 선택한 방법론·패턴: optional typed companion snapshot port; missing companion is an empty capture classification, malformed companion fails closed.
- 검증 근거·종료 기준: companion presence/absence/corruption contracts and restoration classification tests.

## 검증
- [x] RED: schema 2 capture data class requirement test를 먼저 추가해 variant absence failure를 확인한다.
- [x] GREEN: schema 2 package/restore와 schema 1 absence compatibility tests를 통과시킨다.
- [x] REFACTOR: existing manifest, checksum, package/restore state machinery를 재사용한다.
- [x] DOCS: changed source.md와 task result를 동기화한다.
- [x] REVIEW: canonical Markdown/history authority를 backup metadata가 대체하지 않는다.

## 결과
- 변경: `CaptureInboxMetadata` authoritative class, schema 2 manifest, package source, restore target slot을 추가했다. schema 1 payload absence는 empty target slot으로 restore한다.
- 테스트: `cargo test -p cabinet-domain --test backup_package_tests --locked --offline` -> PASS (7); `cargo test -p cabinet-adapters --test durable_backup_package_store_tests --locked --offline` -> PASS (11); `cargo test -p cabinet-adapters --test local_backup_restore_store_tests --locked --offline` -> PASS (12)
- 문서: domain/adapters source.md 동기화 완료.
- 위험/다음: Phase 3 native global shortcut dependency/license gate를 검증해야 한다.
