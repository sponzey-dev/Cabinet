# 작업 003: 지원 backup package schema 경계
Status: Completed

## 목표와 범위
- [x] Schema 1 legacy package and schema 2 current package remain valid with their exact data-class sets.
- [x] Future/unsupported or malformed manifest fails closed before any live workspace mutation.
- 포함: backup manifest decode/validation, package checksums/ownership classes and current schema compatibility.
- 제외: 새로운 package format/schema, restore application and recovery state machine (task004), package receipt (Phase 4).

## 방법 선택
- 현재 순간: domain explicitly supports schema 1 and 2; schema 1 omits capture Inbox metadata, schema 2 includes it. Adapter tests cover both, catalog corruption, symlinks and checksum tampering. No adapter-level future-schema fixture was found.
- 대상 언어·실행 단위: Rust domain manifest contract, `cabinet-adapters` durable backup package integration; isolated synthetic package roots.
- 지배적 위험: unsupported future manifest is accepted or an invalid package mutates live authoritative workspace data.
- 선택한 방법론·패턴: add a future-schema storage-boundary regression before changing implementation; retain exact schema 1/2 compatibility and distinguish manifest authority from package receipt evidence.
- 종료 기준: schema 1 and 2 validate deterministically; malformed/future input returns a stable fail-closed result with live current/history/assets unchanged; focused adapter/domain tests pass.

## 검증
- [x] BASELINE: domain schema bounds and current schema 1/2 adapter evidence inspected; current package tests pass (Phase 3 source baseline).
- [x] RED: code inspection confirmed schema 3 is rejected by the existing domain boundary; the new storage-level case was added before any implementation change, so no forced failing implementation was needed.
- [x] GREEN: package adapter 12/12 and domain manifest 7/7 passed for schema 1/2, malformed/corrupt, checksum tampering and future schema.
- [x] REFACTOR: Not required; decoder and schema support already fail closed.
- [x] DOCS: adapter source index and PROJECT REQ-13 distinguish supported package schemas/source evidence from historical artifact receipt.
- [x] REVIEW: authoritative workspace fingerprint and unsupported manifest bytes remain unchanged; targeted rustfmt and `git diff --check` pass.

## 결과
- 변경: Added an adapter-boundary test proving future schema 3 is rejected without changing authoritative workspace data; the existing decoder already implemented the correct behavior, so no production change was needed.
- 테스트: `durable_backup_package_store_tests` 12/12 and `backup_package_tests` 7/7 passed. Schema 1 omits capture Inbox metadata; schema 2 includes it; schema 3 and malformed/corrupt data fail closed.
- 문서: adapter source index and PROJECT REQ-13 updated; package receipt remains historical/Phase 4 only.
- 위험/다음: Phase 3 still requires restore rollback/restart, data ownership and cross-surface readback verification. Proceed with task004; no compatibility expansion.
