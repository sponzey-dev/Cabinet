# Task 043. Route UI Render and Interaction Regression Gate

## 1. Task Purpose

- [x] 이 태스크의 목적은 Penpot `20260721` 적용 범위의 주요 route UI가 최신 변경 이후에도 일관된 shell, 문구, action wiring, exposure rule을 유지하는지 검증하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 2부터 Phase 10까지의 route render, keyboard, accessibility, internal exposure 검증 목표를 Phase 11 완료 전 최종 회귀 gate로 묶는다.
- [x] 완료 후 Home, Document, Global Search, Knowledge Map, Canvas, Attachments, Backup and Restore의 route-level tests가 통과했다.

## 2. Current Context

- [x] `task040`에서 packaged GUI initial smoke가 통과했다.
- [x] `task041`에서 packaged GUI restart smoke가 통과했다.
- [x] `task042`에서 final evidence/source fingerprint/accessibility/visual contract tests가 통과했다.
- [x] route render/interaction tests는 packaged smoke보다 세밀한 component contract를 검증한다.

## 3. Scope

### Included

- [x] shared shell, route contract, action manifest tests를 실행한다.
- [x] Home, Document, Search overlay, Graph, Canvas, Attachments, Backup render/interaction tests를 실행한다.
- [x] UI exposure audit와 Korean catalog tests를 실행한다.

### Excluded

- [x] 새 feature 구현은 실패가 재현될 때만 최소 수정한다.
- [x] packaged binary를 다시 빌드하지 않는다.
- [x] Git commit 또는 push는 이 태스크에서 수행하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: shared workspace shell과 route/action contract를 검증한다.
- [x] 입력: route model and shell tests.
- [x] 출력: test pass/fail.
- [x] 성공 조건: Search sidebar 제거, top global search, persistent recent document, Penpot design reference가 통과한다.
- [x] 실패 조건: route 이동 시 sidebar 최근 문서가 변하거나 Search route가 다시 노출된다.

### Functional Unit 2

- [x] 구현할 기능: 주요 route render/interaction contract를 검증한다.
- [x] 입력: React component render tests.
- [x] 출력: test pass/fail.
- [x] 성공 조건: route별 필수 action과 empty/error/loading state가 동작한다.
- [x] 실패 조건: 저장, 검색, 첨부, Canvas, Graph, Backup action wiring이 끊긴다.

### Functional Unit 3

- [x] 구현할 기능: internal exposure와 catalog consistency를 검증한다.
- [x] 입력: exposure audit and Korean catalog tests.
- [x] 출력: test pass/fail.
- [x] 성공 조건: 내부 ID, `.md`, path, Git 용어가 user-facing text와 accessible names에 노출되지 않는다.
- [x] 실패 조건: 문서 파일명, 내부 id, snapshot path가 UI에 노출된다.

## 5. Architecture Notes

- [x] 변경되는 계층은 UI render/presenter/controller boundary로 제한했다.
- [x] 도메인/유스케이스에 React 또는 CSS 의존을 추가하지 않았다.
- [x] React component는 presenter/model output만 렌더링한다.
- [x] 외부 시스템 접근은 test double 또는 Tauri boundary contract에만 위치한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값은 새로 추가하지 않았다.
- [x] route tests는 명시적 model/test fixture를 사용한다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않았다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않았다.
- [x] test output을 production log로 연결하지 않았다.
- [x] 민감 정보와 과도한 내부 상태를 기록하지 않았다.

### Field Debug Log

- [x] Field Debug Log는 필요하지 않다.
- [x] 활성화 조건을 추가하지 않았다.
- [x] 민감 정보 마스킹 기준을 변경하지 않았다.

### Development Log

- [x] Development Log는 test runner output과 task completion report로 한정했다.
- [x] 프로덕션 기본 동작에 포함되지 않도록 했다.
- [x] raw document body, absolute profile path, internal IDs를 user-facing evidence text에 포함하지 않았다.

## 8. State Machine Requirements

- [x] Document save, search overlay, Canvas mutation, attachment import, restore state machines를 기존 contract로 검증했다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 추가하지 않았다.
- [x] 실패 상태와 종료 상태는 failing test name으로 표현한다.
- [x] 상태 전이를 테스트 가능하게 유지했다.

## 9. TDD Plan

- [x] route regression test bundle을 먼저 실행했다.
- [x] 실패 테스트가 있으면 실패 이름과 mismatch를 기록한다.
- [x] 실패가 source regression이면 최소 구현을 작성한다.
- [x] 외부 의존성은 test double 또는 model fixture로 대체했다.
- [x] 설정 값 전달 방식 테스트를 확인했다.
- [x] 로그 정책 검증 테스트를 확인했다.
- [x] 테스트 통과 후 구조를 정리했다.

## 10. Implementation Checklist

- [x] `.tasks/task043.md`를 생성했다.
- [x] route UI regression test bundle을 실행했다.
- [x] 실패가 있으면 원인을 확인했다.
- [x] 필요한 경우 최소 수정했다.
- [x] 관련 테스트를 다시 실행했다.
- [x] 계층 간 의존성을 확인했다.
- [x] 외부 의존성이 test/UI boundary에만 있는지 확인했다.
- [x] 설정 값 전달 방식이 명시적인지 확인했다.
- [x] 완료 결과를 기록했다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] route UI regression tests가 모두 통과한다.
- [x] shared shell과 route action wiring이 유지된다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 명시적 상태로 표현되었다.
- [x] 검증 작업과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - shared shell, 주요 route render/interaction, action manifest, exposure audit, Korean catalog tests를 실행했다.
  - 테스트 결과 211개가 모두 통과했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - 생성/수정: `.tasks/task043.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/all_route_shared_shell_tests.ts apps/desktop/tests/shared_shell_visual_contract_tests.ts apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/react_workspace_shell_tests.ts apps/desktop/tests/desktop_shell_shortcut_tests.ts apps/desktop/tests/desktop_route_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/desktop_react_home_render_tests.ts apps/desktop/tests/desktop_personal_workspace_home_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_search_navigation_tests.ts apps/desktop/tests/global_search_overlay_lifecycle_tests.ts apps/desktop/tests/global_search_overlay_presenter_tests.ts apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts apps/desktop/tests/desktop_entry_canvas_contract_tests.ts apps/desktop/tests/desktop_canvas_controller_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_backup_recovery_surface_tests.ts apps/desktop/tests/desktop_backup_recovery_controller_tests.ts apps/desktop/tests/seven_route_exposure_gate_tests.ts apps/desktop/tests/ui_exposure_audit_tests.ts apps/desktop/tests/ko_kr_catalog_tests.ts apps/desktop/tests/core_ui_action_manifest_tests.ts apps/desktop/tests/exploration_ui_action_manifest_tests.ts`: pass, 211 tests
- [x] 검증한 항목을 기록한다.
  - Search는 sidebar route가 아니라 global tool route로 유지된다.
  - 모든 route가 shared shell과 Korean navigation order를 유지한다.
  - route 이동으로 persistent sidebar recent document list가 변하지 않는다.
  - Document/Graph/Canvas/Attachments/Backup action wiring이 유지된다.
  - internal identity, stable error, absolute path, banned English copy, markdown filename 노출이 audit에서 차단된다.
- [x] 남은 위험 요소를 기록한다.
  - Rust native packaged smoke contract와 runtime tests는 별도 최종 검증으로 실행해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - `cargo test` 기반 packaged smoke/native runtime contract를 실행한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [x] 다음 태스크를 `task044.md`로 생성한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
