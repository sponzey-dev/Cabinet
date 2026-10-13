# 작업 017: Release security aggregate gap characterization
Status: Completed

## 목표와 범위
- [x] current unsigned artifact 기준으로 CSP/capability config, package content, dependency/license gate의 증거·누락을 분리했다.
- [x] 이미 있는 config contract가 package content와 dependency/license aggregate를 실제로 덮지 않음을 판별했다.
- 제외: CSP 완화, capability 확대, MCP·remote/shared scope, Apple signing/notarization, 문서 closeout.

## 방법 선택
- 현재 순간: `release_security_config_contract_tests.rs`는 source config의 bounded CSP와 core-only permission을 확인하지만 package content·dependency/license aggregate evidence는 별도 gate인지 불명확하다.
- 대상 언어·실행 단위: Tauri release config test, unsigned package runner/receipt, Cargo dependency metadata and release artifact inspection.
- 지배적 위험: config source pass를 built package security pass로 과장하거나 unrelated dirty-worktree 변경을 release failure로 귀속하는 것.
- 선택한 방법론·패턴: characterization; existing gate를 먼저 bounded 실행하고, missing contract가 확인될 때만 다음 task에서 RED→GREEN으로 추가한다.
- 검증 근거·종료 기준: current artifact와 existing test/output이 각각 검증하는 boundary와 미검증 boundary를 deterministic evidence로 기록한다.

## 검증
- [x] RED: current runner checks app identity/metadata only; source config, unexpected package content, and third-party license/notice have no combined fail-closed contract.
- [x] GREEN: config/bundle tests pass; current runner verifies unsigned metadata and DMG app identity; workspace-only license metadata is GPL-3.0-only for 8 packages.
- [x] REFACTOR: Not applicable; this task changes no product behavior.
- [x] DOCS: Not required; no new gate contract or source responsibility was added.
- [x] REVIEW: evidence used aggregate pass/fail and package count only; no path, token, content, ID, or unrelated diff entered the record.

## 결과
- 변경: no product changes; confirmed missing package-content allowlist and third-party dependency/license notice gate
- 테스트: release CSP/capability and bundle config tests PASS; workspace package license metadata PASS (8)
- 문서: Not required
- 위험/다음: task018 owns fail-closed unexpected package executable/library contract; third-party license/notice needs a separate auditable input decision.
