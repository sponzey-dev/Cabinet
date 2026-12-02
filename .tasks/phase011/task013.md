# 작업 013: Backup Manifest Count Baseline
Status: Completed

## 목표와 범위
- [x] native backup runtime이 canonical source manifest와 일치하는 safe complete manifest를 생성·preview한다.
- [x] manifest count assertion이 새 canonical source 범위를 정확히 반영한다.
- 제외: backup format/schema 변경, restore state machine, REST/MCP work

## 방법 선택
- 현재 순간: desktop backup recovery test는 safe manifest source count를 8로 기대하지만 current runtime은 9를 반환한다.
- 대상 언어·실행 단위: Rust desktop backup runtime integration test와 canonical package store contract
- 지배적 위험: 실제 source 추가를 누락시키거나 test 숫자만 변경해 unsafe/noncanonical source를 허용하는 것
- 선택한 방법론·패턴: source-list characterization, manifest fixture/contract readback, minimal test or source correction
- 검증 근거·종료 기준: manifest entry sources/count가 canonical package contract와 safe preview/readback에서 일치한다.

## 검증
- [x] RED: existing backup manifest count failure 재현
- [x] GREEN: canonical `CaptureInboxMetadata`를 포함한 9-entry manifest assertion으로 갱신
- [x] REFACTOR: backup runtime focused regressions
- [x] DOCS: Not required — source package contract는 이미 9 data class를 구현했고 stale integration assertion만 수정
- [x] REVIEW: preview JSON의 checksum/body/object bytes/root path 비노출 assertion을 유지

## 결과
- 변경: desktop backup recovery integration manifest assertions를 current canonical source order에 동기화
- 테스트: `cargo test -p cabinet-desktop-shell --test backup_recovery_runtime_tests --locked --offline` -> PASS (5)
- 문서: Not required
- 위험/다음: Phase 0 broader adapter/desktop baseline 재검증 후 docs-only status reconciliation을 수행한다.
