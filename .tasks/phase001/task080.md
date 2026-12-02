# Task 080. 패키지 문서 이력·비교·복원 UX smoke

## 1. Task Purpose
- [x] 실제 macOS packaged 앱에서 문서 이력 조회, 비교, 복원 검토 취소, 재검토 확인과 durable readback을 검증한다.
- [x] `.tasks/plan.md`의 keyboard-only 문서 작성/저장/이력 비교/복원 취소 release gate에 기여한다.
- [x] 완료 후 packaged smoke evidence가 문서 version workflow를 명시적으로 포함한다.

## 2. Current Context
- [x] 기존 packaged smoke는 문서 생성/편집/저장/재열기와 workspace backup restore를 검증한다.
- [x] document version history/diff/restore UI는 unit/render 테스트만 있고 packaged WebView action journey에는 없다.
- [x] 생성 후 저장된 문서는 최소 두 version을 가지므로 현재 package fixture에서 history restore를 수행할 수 있다.
- [x] smoke output은 원문, 절대 경로, 내부 ID를 보고하지 않는 sanitized report만 허용한다.

## 3. Scope
### Included
- [x] document history inspector 열기, history load, 현재-과거 diff 열기/닫기를 packaged workflow에 추가한다.
- [x] restore preview -> review -> cancel 후 다시 review -> confirm 흐름을 수행한다.
- [x] 복원 완료 후 문서 Saved 상태와 history 증가를 durable readback으로 검증한다.
### Excluded
- [x] backup restore workflow를 변경하지 않는다.
- [x] conflict/missing/recovery failure injection을 packaged smoke에 추가하지 않는다.
- [x] 다른 OS package를 실행하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 현재 열린 packaged document이고 출력은 history entry 2개 이상과 semantic compare workspace다.
- [x] compare 결과에 close action과 diff state가 존재해야 성공한다.
- [x] 내부 version ID를 smoke report에 저장하지 않는다.
### Functional Unit 2
- [x] 첫 restore review에서 cancel하면 restore command 없이 `PreviewReady`로 돌아온다.
- [x] 두 번째 review에서 confirm하면 `Applying -> Applied`가 되고 document root는 Saved가 된다.
- [x] 완료 후 history entry 수가 증가해야 durable readback 성공이다.
### Functional Unit 3
- [x] smoke state machine에 `DocumentVersionWorkflowVerified`를 명시한다.
- [x] failure stage는 history/diff/restoreCancel/restoreConfirm/restoreReadback으로 구분한다.
- [x] sanitized result의 action/durable count에 workflow를 포함한다.

## 5. Architecture Notes
- [x] smoke는 UI adapter의 공개 `data-action`과 semantic state만 사용한다.
- [x] native command를 직접 호출해 UI를 우회하지 않는다.
- [x] version ID는 DOM callback 내부에서만 opaque하게 유지하고 report에는 기록하지 않는다.
- [x] 제품 usecase/domain 동작을 smoke 코드에 복제하지 않는다.

## 6. Configuration Rules
- [x] 기존 packaged smoke mode bootstrap만 사용한다.
- [x] runtime 환경 값을 재조회하거나 변경하지 않는다.
- [x] timeout, warmup, sample count의 기존 명시적 options 전달을 유지한다.

## 7. Logging Requirements
### Product Log
- [x] smoke 전용 Product Log를 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] failure stage와 sanitized stable error code만 smoke report에 남긴다.
- [x] 문서 본문, 제목, 파일명, version/operation ID를 report하지 않는다.

## 8. State Machine Requirements
- [x] `DocumentReopened -> document_version_verified -> DocumentVersionWorkflowVerified`를 추가한다.
- [x] 다음 graph workflow는 새 상태에서만 시작한다.
- [x] 어느 stage에서든 failure는 terminal `Failed`로 전이한다.

## 9. TDD Plan
- [x] state transition RED 테스트를 먼저 수정한다.
- [x] DOM fake로 history/diff/restore action 순서와 cancel-before-confirm 계약을 검증한다.
- [x] packaged runner가 version workflow evidence가 없는 결과를 거부하는 테스트를 추가한다.
- [x] smoke unit tests, runner tests, asset build를 실행한다.

## 10. Implementation Checklist
- [x] smoke state/event와 failure stage를 확장한다.
- [x] document version workflow helper를 구현한다.
- [x] action/durable evidence와 runner validation을 확장한다.
- [x] 관련 tests와 build를 실행한다.
- [x] 가능한 경우 실제 packaged UI smoke를 실행하고 불가능하면 정확한 제약을 기록한다.

## 11. Validation Checklist
- [x] UI action만으로 history, diff, restore를 완료한다.
- [x] cancel 이전에는 restore write가 없다.
- [x] confirm 이후 Saved current와 증가한 history를 읽는다.
- [x] sanitized output에 내부 ID/path/body가 없다.
- [x] 기존 graph/canvas/assets/backup workflows가 유지된다.
- [x] active platform은 macOS만 검증한다.

## 12. Completion Report
- [x] 변경 파일과 state/action 계약을 기록한다.
- [x] 테스트와 실제 package 실행 결과를 구분해 기록한다.
- [x] 남은 failure-injection 또는 async large diff 범위를 기록한다.

### 완료 결과

- packaged smoke 상태머신에 `DocumentVersionWorkflowVerified`를 추가하고, 문서 재열기 뒤 이력 탭, 2개 이상 이력 readback, current-version diff 열기/닫기, 복원 검토 취소, 재검토 확인, 복원 후 새 이력 readback을 실제 UI action으로 연결했다.
- smoke runner가 `document_version_workflow_verified=true`가 없거나 false인 결과를 거부하도록 계약을 강화했고 evidence의 surface 목록에 `document-version`을 기록했다.
- clean profile에서 projection runtime이 레거시 version root를 선택하는 초기화 결함을 재현하고, 시작 migration이 권위 `document-versions`와 `document-current-pointers` root를 자동 생성하도록 수정했다.
- 백업 package, restore target, workspace reopen, restore projection catalog가 레거시 version/pointer 경로를 혼용하던 결함을 권위 저장소 계약으로 통일했다.
- `CleanupRequired` restore 상태의 durable 이름과 decode 계약을 추가해 재시작 시 `invalid`로 손상되지 않게 했다.
- 실제 macOS package smoke를 clean profile로 1회, 같은 bundle 재사용으로 1회 실행했다. 두 실행 모두 `sample_count=200`, `p95_ms=14`, `error_count=0`, `action_count=100`, `durable_readback_count=35`로 통과했다.
- evidence는 `.tasks/release/packaged-ui-smoke-phase012.md`에 생성됐고 문서 본문, 첨부 bytes, 절대 경로가 포함되지 않았다.

### 실행한 검증

- `cargo test -p cabinet-desktop-shell --test document_store_migration_tests`: 6 passed.
- `cargo test -p cabinet-adapters --test durable_backup_package_store_tests --test local_backup_restore_store_tests`: 14 passed.
- `cargo test -p cabinet-adapters --test local_current_document_projection_catalog_tests`: 1 passed.
- `cargo test -p cabinet-desktop-shell --test backup_recovery_runtime_tests`: 관련 4개 중 전체 회귀 실행과 수정 후 핵심 restore operation 재실행을 통과했다.
- `cargo test -p cabinet-desktop-shell --test phase011_upgrade_backup_restore_e2e`: 1 passed.
- `cargo test -p cabinet-desktop-shell --test packaged_ui_smoke_contract`: 14 passed.
- `node --test --experimental-strip-types apps/desktop/tests/packaged_ui_smoke_tests.ts scripts/desktop_packaged_ui_smoke_tests.mjs`: 11 passed.
- `scripts/run_desktop_packaged_ui_smoke.sh` 및 `scripts/run_desktop_packaged_ui_smoke.sh --reuse-existing`: 모두 passed.
- `git diff --check`: passed.

### 남은 범위

- large diff는 현재 50 hunk window와 `TooLarge` restore 차단으로 동기 UI 안전성을 확보했지만, plan의 선택적 background diff 생성은 아직 구현하지 않았다.
- attachment workflow는 packaged smoke에 포함되어 있으나 document inspector 내부의 keyboard-only attach/open/unlink 전 과정을 별도 evidence 항목으로 더 세분화할 수 있다.

## 13. Next Task Decision Hook
- [x] Phase 5/6 남은 attachment inline UX와 release evidence를 평가한다.
- [x] 다음 가장 높은 gap을 2~3개 기능으로 제한해 생성하고 실행한다.

## 14. Stop Conditions
- [x] packaged fixture가 두 version을 만들지 못한다.
- [x] current package binary를 실행할 수 없다.
- [x] document restore UI가 stable semantic selector를 제공하지 않는다.
- [x] smoke report를 sanitize할 수 없다.
