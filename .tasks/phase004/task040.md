# Task 040. Packaged GUI Initial Workflow Smoke Verification

## 1. Task Purpose

- [x] 이 태스크의 목적은 생성된 release binary가 packaged GUI initial workflow smoke를 실제 Tauri window에서 수행할 수 있는지 확인하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 11의 `macOS packaged app smoke에서 Home, Document, Global Search, Knowledge Map, Canvas, Attachments, Backup and Restore 확인` 목표에 직접 기여한다.
- [x] 완료 후 initial packaged UI smoke가 clean profile에서 문서, 이력, 그래프, 캔버스, 첨부, 백업/복원, 접근성 측정까지 통과한 상태가 되었다.

## 2. Current Context

- [x] `task038`에서 macOS `.app` package build가 통과했다.
- [x] `task039`에서 non-GUI packaged smoke와 native report contract가 통과했다.
- [x] `target/release/cabinet-desktop-shell --packaged-ui-smoke <profile-root>`는 Tauri window를 띄우고 JS packaged smoke workflow를 실행한 뒤 structured stdout을 출력하도록 구현되어 있다.
- [x] restart smoke와 visual smoke는 initial smoke 결과를 기준으로 후속 태스크에서 실행한다.

## 3. Scope

### Included

- [x] clean temporary profile root를 생성한다.
- [x] `target/release/cabinet-desktop-shell --packaged-ui-smoke <profile-root>`를 실행한다.
- [x] stdout marker, exit code, p95 budget, workflow evidence를 확인한다.

### Excluded

- [x] restart verification은 이 태스크에서 다루지 않는다.
- [x] 별도 Penpot pixel baseline comparison은 이 태스크에서 다루지 않는다.
- [x] smoke workflow 자체의 기능 확장은 실패 원인이 명확할 때만 최소 수정한다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: clean packaged smoke profile을 준비한다.
- [x] 입력: local temporary directory.
- [x] 출력: profile root path.
- [x] 성공 조건: profile root가 존재하고 app data를 격리한다.
- [x] 실패 조건: 기존 사용자 workspace나 repository fixture를 오염시킨다.

### Functional Unit 2

- [x] 구현할 기능: packaged GUI initial workflow smoke를 실행한다.
- [x] 입력: release binary, clean profile root.
- [x] 출력: structured stdout과 process exit code.
- [x] 성공 조건: `phase015_packaged_ui_smoke_initial=passed`, `error_count=0`, p95 300ms 이하, required workflow markers true.
- [x] 실패 조건: Tauri window launch failure, route action missing, workflow readback failure, UI error, performance budget 초과가 발생한다.

### Functional Unit 3

- [x] 구현할 기능: 실패 시 stable non-sensitive failure stage와 error code를 기록한다.
- [x] 입력: smoke stdout/stderr와 exit code.
- [x] 출력: task completion report 또는 최소 patch.
- [x] 성공 조건: 실패 원인이 사용자 데이터, 내부 path, raw document body 없이 stable code로 식별된다.
- [x] 실패 조건: raw path/document content/debug dump가 report에 노출된다.

## 5. Architecture Notes

- [x] 변경되는 계층은 desktop UI controller/render contract 또는 Tauri smoke boundary로 제한했다.
- [x] 도메인, 유스케이스, 어댑터, 인프라 책임을 구분했다.
- [x] 의존성 방향이 안쪽으로 향하는지 확인했다.
- [x] 외부 시스템 접근은 packaged smoke profile filesystem과 Tauri boundary에만 위치한다.
- [x] smoke mode는 explicit process argument로만 활성화하고 production 기본 app에는 노출하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값은 새로 추가하지 않았다.
- [x] 최초 수신 이후 환경 값을 전역 상수처럼 사용하지 않았다.
- [x] profile root는 command argument로 명시 전달했다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않았다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않았다.
- [x] smoke stdout을 production log로 연결하지 않았다.
- [x] 민감 정보와 과도한 내부 상태를 기록하지 않았다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않았다.
- [x] 활성화 조건을 추가하지 않았다.
- [x] 민감 정보 마스킹 기준을 변경하지 않았다.
- [x] 보존 범위와 사용 범위를 변경하지 않았다.

### Development Log

- [x] Development Log는 smoke command output과 task completion report로 한정했다.
- [x] 프로덕션 기본 동작에 포함되지 않도록 했다.
- [x] 테스트 완료 후 runtime 로그를 추가하지 않았다.

## 8. State Machine Requirements

- [x] packaged GUI smoke는 기존 `PackagedUiSmokeState`를 사용한다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 추가하지 않았다.
- [x] 상태 목록은 `Booting -> HomeReady -> DocumentSaved -> ... -> Passed | Failed` 계열의 smoke stage로 검증했다.
- [x] 실패 상태와 종료 상태는 smoke report validation error code로 표현했다.
- [x] 상태 전이를 테스트 가능하게 유지했다.

## 9. TDD Plan

- [x] 기존 packaged UI smoke state/contract tests가 통과한 상태에서 실행했다.
- [x] 테스트 대상은 actual packaged initial GUI workflow다.
- [x] 정상 케이스는 stdout marker와 exit code 0으로 검증했다.
- [x] 실패 케이스는 stable error code와 failure stage로 기록했다.
- [x] 경계값은 sample_count, p95_ms, action_count, durable_readback_count로 검증했다.
- [x] 외부 의존성은 clean temporary profile로 격리했다.
- [x] 설정 값 전달 방식은 profile root argument로 검증했다.
- [x] 로그 정책 검증은 stdout marker가 raw document body나 internal document file name을 포함하지 않는 것으로 확인했다.
- [x] 상태 전이는 existing `PackagedUiSmokeState` tests로 선행 검증했다.
- [x] 실패 시 테스트를 통과하는 최소 수정만 작성했다.
- [x] 테스트 통과 후 구조를 정리했다.

## 10. Implementation Checklist

- [x] `.tasks/task040.md`를 생성했다.
- [x] clean smoke profile root를 생성했다.
- [x] packaged GUI initial smoke command를 실행했다.
- [x] process exit code와 structured stdout marker를 확인했다.
- [x] 실패가 있으면 원인을 확인했다.
- [x] 필요한 경우 최소 수정했다.
- [x] 계층 간 의존성을 확인했다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인했다.
- [x] 설정 값 전달 방식이 명시적인지 확인했다.
- [x] 관련 검증 명령을 실행했다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] packaged GUI initial smoke가 통과한다.
- [x] 선행 package/non-GUI smoke가 통과한 상태에서 실행되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 명시적 smoke state로 표현되었다.
- [x] 검증 작업과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - 최신 desktop assets와 Tauri release package를 재빌드했다.
  - clean profile에서 packaged GUI initial workflow smoke를 실행했다.
  - 이전 실패였던 Canvas note workflow는 최신 bundle 재빌드 후 통과했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - 수정: `.tasks/task040.md`
  - 검증 대상 변경 파일: `apps/desktop/src/packaged_ui_smoke.ts`, `apps/desktop/src/desktop_entry.ts`, `apps/desktop/src/react_workspace_shell.ts`, `apps/desktop/src/react_document_authoring_workbench.ts`, `apps/desktop/src/tauri_desktop_transport.ts`, `apps/desktop/src/tauri_navigator_transport.ts`, `apps/desktop/src/packaged_accessibility_measurement_port.ts`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node scripts/build_desktop_assets.mjs`: pass
  - `npm exec -- tauri build`: pass
  - `target/release/cabinet-desktop-shell --packaged-ui-smoke /tmp/sponzey-cabinet-packaged-ui-smoke.eWd5CK`: pass
- [x] 검증한 항목을 기록한다.
  - `phase015_packaged_ui_smoke_initial=passed`
  - `sample_count=200`
  - `p95_ms=39`
  - `error_count=0`
  - `action_count=134`
  - `durable_readback_count=61`
  - `visual_artifact_count=40`
  - `visual_screenshot_count=30`
  - `accessibility_visible_control_count=182`
  - `accessibility_named_control_count=182`
  - `accessibility_internal_exposure_count=0`
  - `document_version_workflow_verified=true`
  - `document_attachment_workflow_verified=true`
  - `attachment_import_completed=true`
  - `attachment_current_readback_verified=true`
  - `attachment_document_readback_verified=true`
  - `canvas_text_edit_readback_verified=true`
  - `keyboard_document_workflow_verified=true`
  - `graph_link_fixture_saved=true`
  - `graph_local_edge_verified=true`
  - `graph_global_edge_verified=true`
  - `graph_safe_labels_verified=true`
- [x] 남은 위험 요소를 기록한다.
  - `attachment_restart_readback_verified=false`는 initial smoke 범위 밖이며 restart smoke에서 검증해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 같은 profile root `/tmp/sponzey-cabinet-packaged-ui-smoke.eWd5CK`로 packaged restart smoke를 실행한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [x] 다음 태스크를 `task041.md`로 생성한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
