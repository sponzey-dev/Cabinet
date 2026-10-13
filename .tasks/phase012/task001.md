# 작업 001: macOS bundle version·platform baseline
Status: Completed

## 목표와 범위
- [x] Tauri release config가 unsigned app+dmg, arm64, macOS 26.0과 bundle version mapping을 선언한다.
- [x] config contract test가 이전 version·app-only·낮은 minimum OS를 거부한다.
- 제외: app icon 제작·승인, full package runner, CSP/capability 강화와 product usecase 변경.

## 방법 선택
- 현재 순간: `tauri.conf.json`은 `0.1.0`, `app` target, null CSP이며 existing bundle은 minimum macOS 10.13이다.
- 대상 언어·실행 단위: JSON Tauri config와 Rust/Node config contract test.
- 지배적 위험: release label과 Apple bundle numeric version 규칙을 혼동하거나 host 결과를 이전 macOS 지원으로 주장하는 것.
- 선택한 방법론·패턴: TDD; generated bundle metadata를 검사하는 adapter-boundary contract.
- 검증 근거·종료 기준: 새 contract가 RED 후 config-only 최소 변경으로 통과하고 config/version/build target을 관찰 가능하게 고정한다.

## 검증
- [x] RED: current config가 bundle baseline test에서 실패한다 (`version=0.1.0`).
- [x] GREEN: 최소 config와 집중 test가 통과한다.
- [x] REFACTOR: 단일 JSON parser helper로 metadata assertion을 유지하고 재검증한다.
- [x] DOCS: `apps/desktop/src-tauri/source.md` release config 항목을 동기화한다.
- [x] REVIEW: targeted diff·계층·민감정보·whitespace를 확인한다.

## 결과
- 변경: `tauri.conf.json`의 bundle baseline, JSON contract test, source index
- 테스트: `cargo test -p cabinet-desktop-shell --test release_bundle_config_contract_tests` -> PASS (1)
- 문서: `apps/desktop/src-tauri/source.md` 추가
- 위험/다음: app icon approval은 별도 Phase 0 task로 남긴다. full Tauri build와 artifact provenance는 다음 task다.
