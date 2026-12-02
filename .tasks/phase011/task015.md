# 작업 015: Backup Manifest E2E Contract Alignment
Status: Completed

## 목표와 범위
- [x] phase011 upgrade/backup/restore E2E가 canonical 9-class manifest를 검증한다.
- [x] upgraded fixture의 backup/restore readback 안전 계약을 보존한다.
- 제외: manifest schema 변경, package payload 변경, P3 transport work

## 방법 선택
- 현재 순간: full desktop suite의 phase011 E2E가 stale 8-entry assertion으로 실패한다. task013은 runtime integration을 9-class contract로 이미 정렬했다.
- 대상 언어·실행 단위: Rust desktop phase011 backup/restore E2E test
- 지배적 위험: archive fixture가 new authoritative capture Inbox metadata class를 누락한 채 통과하는 것
- 선택한 방법론·패턴: existing failing E2E characterization, canonical source order assertion, focused then full desktop regression
- 검증 근거·종료 기준: E2E manifest entry count/class order가 `BackupDataClass::ALL`과 일치하고 restore/reopen readback을 유지한다.

## 검증
- [x] RED: full desktop suite의 8-entry E2E failure 확인
- [x] GREEN: 9-class canonical assertion
- [x] REFACTOR: focused E2E regression
- [x] DOCS: Not required — canonical package source/schema is unchanged; stale test expectation만 갱신
- [x] REVIEW: capture Inbox metadata class와 existing safe preview/readback assertions를 함께 확인

## 결과
- 변경: phase011 backup/restore E2E manifest assertions를 canonical 9-class source order로 동기화
- 테스트: `cargo test -p cabinet-desktop-shell --test phase011_upgrade_backup_restore_e2e --locked --offline` -> PASS (1)
- 문서: Not required
- 위험/다음: full desktop suite 재검증 후 Phase 0 완료를 판정한다.
