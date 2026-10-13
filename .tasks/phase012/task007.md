# 작업 007: Future migration ledger refusal
Status: Completed

## 목표와 범위
- [x] migration runner가 current plan에 없는 applied version을 unknown/future schema로 fail-closed 처리한다.
- [x] refusal은 ledger를 기록하거나 migration step을 실행하지 않고 lock을 해제한다.
- 제외: 새 schema migration, legacy authoring document copy behavior, backup/restore feature 변경.

## 방법 선택
- 현재 순간: local ledger parser는 `999`를 유효한 정렬된 version으로 읽고 runner는 plan membership을 검증하지 않는다.
- 대상 언어·실행 단위: core migration state machine and fake-store unit test.
- 지배적 위험: future ledger를 기존 app이 정상 완료로 오인하거나, 거부 중 ledger를 덮어써 data loss를 만드는 것.
- 선택한 방법론·패턴: TDD; explicit `UnsupportedVersion` error transition before any record call.
- 검증 근거·종료 기준: future applied version yields failed outcome, no recorded version, and released lock.

## 검증
- [x] RED: `UnsupportedVersion` contract 부재로 future ledger test가 compile하지 못했다.
- [x] GREEN: core와 durable local-store tests가 통과했다 (14, 7).
- [x] REFACTOR: plan membership check를 applied-version read 직후, record loop 전으로 단일화했다.
- [x] DOCS: `crates/cabinet-core/src/source.md` migration contract를 동기화했다.
- [x] REVIEW: future ledger가 그대로 남고 record call 없이 lock이 해제됨을 확인했다. 전체 formatter는 기존 worktree 포맷 차이로 실패했으며 이번 task는 그 변경을 건드리지 않았다.

## 결과
- 변경: `UnsupportedVersion` migration error와 write-free future ledger guard
- 테스트: `cargo test -p cabinet-core --test migration_tests` -> PASS (14); `cargo test -p cabinet-adapters --test local_migration_store_tests` -> PASS (7)
- 문서: `crates/cabinet-core/src/source.md` 갱신
- 위험/다음: legacy authoring migration and phase011 fixture evidence는 별도 integration task에서 재검증한다.
