# Task 003. Shared Shell Visual Token Exact Gate

## 1. Task Purpose

- [x] Penpot `20260721` design contract의 root palette와 typography가 실제 CSS root에 정확히 반영되는지 테스트로 고정한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 2 `Design Tokens and Shared Workspace Shell`의 CSS token acceptance를 완료하는 데 기여한다.
- [x] 완료 후 CSS root는 contract module의 `Noto Sans KR`, body `15/1.65`, palette 6개 핵심 색상과 직접 비교되어야 한다.

## 2. Current Context

- [x] Task 001에서 Penpot `20260721` 정적 design contract를 추가했다.
- [x] Task 002에서 shell markup, route label, search placeholder, palette 선행 값을 `20260721`로 전환했다.
- [x] Task 002 완료 시점의 CSS root에는 `font-size: 15px`가 없고 `line-height: 1.45`가 남아 있어 typography 계약이 완전하지 않았다.
- [x] 이번 태스크는 기능 추가가 아니라 Phase 2 완료 기준을 강화하는 Tidy First 성격의 검증 보강이다.

## 3. Scope

### Included

- [x] `shared_shell_visual_contract_tests.ts`에서 Penpot `20260721` contract module을 import한다.
- [x] CSS `:root`가 contract palette와 typography 값을 정확히 포함하는지 검증한다.
- [x] CSS `:root`에 `font-size: 15px`와 `line-height: 1.65`를 적용한다.

### Excluded

- [x] route별 layout 변경은 다루지 않는다.
- [x] Home/Document/Graph/Canvas/Assets/Backup 화면 재배치는 다루지 않는다.
- [x] Penpot screenshot visual comparison 도구는 다루지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: CSS root token exact-match 테스트를 추가한다.
- [x] 입력: `apps/desktop/public/styles.css`, `PENPOT_20260721_PALETTE`, `PENPOT_20260721_TYPOGRAPHY`.
- [x] 출력: node test pass/fail.
- [x] 성공 조건: root font family, font size, line height, canvas, ink, teal, blue, amber, rose 값이 contract와 일치한다.
- [x] 실패 조건: contract와 다른 hardcoded 색상 또는 typography 값이 root에 남는다.

### Functional Unit 2

- [x] 구현할 기능: CSS root typography를 Penpot `20260721` 기준으로 보정한다.
- [x] 입력: CSS root.
- [x] 출력: `font-size: 15px`, `line-height: 1.65`.
- [x] 성공 조건: visual contract test와 기존 shell visual tests가 모두 통과한다.
- [x] 실패 조건: compact UI text, viewport bound, toolbar persistence tests가 회귀한다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop CSS/test 계층이다.
- [x] Domain, Usecase, Adapter, Infrastructure는 변경하지 않았다.
- [x] CSS token은 runtime config가 아니며 component가 환경 값을 읽지 않는다.
- [x] test는 static contract와 CSS source를 비교하고 production runtime에 Penpot API 의존을 추가하지 않는다.
- [x] 외부 시스템 접근은 없다.
- [x] 전역 mutable state, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값은 사용하지 않았다.
- [x] 디자인 token은 CSS root와 static contract에 고정했다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않았다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크는 Product Log를 추가하지 않았다.

### Field Debug Log

- [x] 이 태스크는 Field Debug Log를 추가하지 않았다.

### Development Log

- [x] 이 태스크는 Development Log를 추가하지 않았다.
- [x] 테스트 출력은 node test runner 결과로 제한했다.
- [x] 프로덕션 기본 동작에 포함되는 로그를 추가하지 않았다.

## 8. State Machine Requirements

- [x] 이 태스크에는 새 상태머신이 필요 없다.
- [x] 복잡한 내부 흐름을 boolean flag 조합으로 만들지 않았다.

## 9. TDD Plan

- [x] 실패하는 visual contract test를 먼저 작성했다.
- [x] 테스트 대상은 CSS root token이다.
- [x] 정상 케이스는 contract의 palette/typography exact match를 검증한다.
- [x] 실패 케이스는 누락된 `font-size: 15px`와 잘못된 `line-height: 1.45`로 확인했다.
- [x] 외부 의존성은 없다.
- [x] 설정 값 전달 방식 테스트는 환경 값을 사용하지 않는 source-level 검증으로 대체했다.
- [x] 로그 정책 검증은 Product/Field/Development Log 미추가로 기록했다.
- [x] 상태 전이가 없으므로 상태 전이 테스트는 작성하지 않았다.
- [x] 테스트를 통과하는 최소 구현만 작성했다.
- [x] 테스트 통과 후 구조를 정리했다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성했다.
- [x] 실패하는 테스트를 확인했다.
- [x] 최소 구현을 작성했다.
- [x] 계층 간 의존성을 확인했다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인했다.
- [x] 설정 값 전달 방식이 명시적인지 확인했다.
- [x] 필요한 로그를 정책에 맞게 추가하지 않았음을 확인했다.
- [x] 상태 관리가 필요 없는지 확인했다.
- [x] 중복과 구조 문제를 정리했다.
- [x] 모든 관련 테스트를 실행했다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항:
  - `shared_shell_visual_contract_tests.ts`에 Penpot `20260721` root token exact-match 테스트를 추가했다.
  - CSS root에 `font-size: 15px`, `line-height: 1.65`를 추가했다.
- [x] 생성하거나 수정한 파일:
  - `apps/desktop/tests/shared_shell_visual_contract_tests.ts`
  - `apps/desktop/public/styles.css`
  - `.tasks/task003.md`
- [x] 실행한 테스트 명령과 결과:
  - `node --test --experimental-strip-types apps/desktop/tests/shared_shell_visual_contract_tests.ts`
  - 첫 실행 결과: 10개 중 1개 실패. 실패 원인: CSS root에 `font-size: 15px` 누락.
  - `node --test --experimental-strip-types apps/desktop/tests/shared_shell_visual_contract_tests.ts apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/react_workspace_shell_tests.ts apps/desktop/tests/ko_kr_catalog_tests.ts apps/desktop/tests/desktop_react_home_render_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts apps/desktop/tests/desktop_react_navigator_render_tests.ts apps/desktop/tests/desktop_backup_recovery_surface_tests.ts apps/desktop/tests/penpot_20260721_design_contract_tests.ts`
  - 최종 결과: 113개 테스트 통과, 실패 0.
- [x] 검증한 항목:
  - CSS root palette/typography가 static design contract와 일치한다.
  - compact text, focus, viewport bound, graph/canvas bounded row, canvas toolbar, document attachment/inspector geometry tests가 회귀하지 않았다.
  - production runtime에 Penpot API 의존을 추가하지 않았다.
- [x] 남은 위험 요소:
  - 실제 Penpot screenshot 대비 visual comparison은 아직 구현되지 않았다.
  - route별 Home/Document/Search/Graph/Canvas/Attachments/Backup layout fidelity는 후속 task에서 보강해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용:
  - Task 004는 Phase 3 `Home / Unified Workspace`의 Penpot `01` board 적용 범위 중 실제 Home projection, first-line title, empty/loading/failed 상태, no fixture document 검증을 다뤄야 한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] Phase 2의 shell/token 핵심 gate는 완료되었다.
- [x] 남은 목표 중 다음 우선순위는 Phase 3 `Home / Unified Workspace`다.
- [x] 다음 태스크는 Home route의 실제 projection 표시, 최근 문서/지식 지도 표시, 내부 정보 비노출 검증으로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크는 `AGENTS.md` 원칙과 충돌하지 않는다.
- [x] 다음 태스크 파일명은 `.tasks/task004.md`다.
- [ ] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
