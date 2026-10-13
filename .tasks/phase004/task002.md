# Task 002. Shared Shell 20260721 Reference and Token Alignment

## 1. Task Purpose

- [x] 공통 workspace shell을 Penpot `20260721` 디자인 기준으로 전환한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 2 `Design Tokens and Shared Workspace Shell` 중 design reference, primary navigation label, topbar search copy, base token 정렬에 기여한다.
- [x] 완료 후 shell은 `penpot-20260721` 기준을 노출하고, sidebar Search 메뉴 없이 Penpot의 6개 primary route label을 사용한다.

## 2. Current Context

- [x] Task 001에서 Penpot `20260721` 정적 design contract와 테스트를 추가했다.
- [x] 기존 `react_workspace_shell.ts`는 `data-design-reference="penpot-20260713"`를 출력했다.
- [x] 기존 한국어 catalog는 `백업 및 복원`, `검색어를 입력하세요`처럼 Penpot `20260721`과 다른 문구를 포함했다.
- [x] 기존 CSS root token은 `#0d9083`, `#101923`, `#f7f9fb`, Inter/Pretendard 기반으로 Penpot `20260721` token과 달랐다.

## 3. Scope

### Included

- [x] shell root `data-design-reference`를 `penpot-20260721`로 전환한다.
- [x] primary navigation label과 search placeholder를 Penpot `20260721` 문구로 전환한다.
- [x] root palette/typography token을 Penpot `20260721` 계약과 일치시키는 선행 변경을 적용한다.

### Excluded

- [x] Home route layout 재배치는 다루지 않는다.
- [x] Document editor toolbar와 inspector 재배치는 다루지 않는다.
- [x] Global Search overlay route 구현은 다루지 않는다.
- [x] CSS root token exact-match gate는 후속 Task 003으로 분리한다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: shell이 `penpot-20260721` design reference를 출력한다.
- [x] 입력: `createWorkspaceShellElement` options.
- [x] 출력: root markup의 `data-design-reference`.
- [x] 성공 조건: 모든 shell 사용 화면에서 `penpot-20260721`이 표시된다.
- [x] 실패 조건: `penpot-20260713`이 user-facing route markup에 남는다.

### Functional Unit 2

- [x] 구현할 기능: primary navigation과 topbar search copy를 Penpot 문구로 맞춘다.
- [x] 입력: `KO_KR_MESSAGES`, `createWorkspaceShellModel`.
- [x] 출력: `홈`, `문서`, `지식 지도`, `캔버스`, `첨부 파일`, `백업과 복원`, `문서와 첨부 파일 검색`.
- [x] 성공 조건: Search는 primary navigation에 없고 topbar/global search copy만 존재한다.
- [x] 실패 조건: `백업 및 복원`, `검색어를 입력하세요`, sidebar Search active item이 남는다.

### Functional Unit 3

- [x] 구현할 기능: CSS root token을 Penpot palette와 typography로 맞춘다.
- [x] 입력: CSS root.
- [x] 출력: `Noto Sans KR`, `#0F8F83`, `#18212B`, `#F4F7F8`, `#4E72E6`, `#D89A20`, `#D85C7B`.
- [x] 성공 조건: shell/render/catalog tests가 새 기준을 검증한다.
- [x] 실패 조건: 기존 `20260713` dominant token이 root 기준으로 남는다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop UI presenter/catalog/CSS/test 계층이다.
- [x] Domain, Usecase, Adapter, Infrastructure는 변경하지 않았다.
- [x] Shell component는 Penpot API를 호출하지 않는다.
- [x] `penpot_20260721_design_contract.ts`의 정적 값은 test 기준으로만 사용한다.
- [x] route navigation controller의 business behavior는 이 태스크에서 변경하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않았다.
- [x] 환경 값을 사용하지 않았다.
- [x] font와 palette는 runtime 중간 설정이 아니라 CSS/design contract에 고정했다.
- [x] 숨겨진 설정 조회를 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크는 Product Log를 추가하지 않았다.

### Field Debug Log

- [x] 이 태스크는 Field Debug Log를 추가하지 않았다.

### Development Log

- [x] 이 태스크는 Development Log를 추가하지 않았다.

## 8. State Machine Requirements

- [x] 이 태스크에는 새 상태머신이 필요 없다.
- [x] Search overlay lifecycle은 후속 task에서 다룬다.

## 9. TDD Plan

- [x] 실패하는 shell render/catalog token 테스트를 먼저 작성했다.
- [x] 테스트 대상은 shell markup, catalog output, CSS root token 선행 값이다.
- [x] 정상 케이스는 `penpot-20260721`, 6개 route label, search placeholder, palette token을 검증한다.
- [x] 실패 케이스는 `penpot-20260713`, `백업 및 복원`, `검색어를 입력하세요` 잔존 여부를 검증한다.
- [x] 외부 의존성은 없다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정했다.
- [x] 실패하는 테스트를 확인했다.
- [x] 최소 구현을 작성했다.
- [x] 계층 간 의존성을 확인했다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인했다.
- [x] 설정 값 전달 방식이 명시적인지 확인했다.
- [x] 로그를 추가하지 않았는지 확인했다.
- [x] 새 상태머신이 필요 없는지 확인했다.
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
  - shell root design reference를 `penpot-20260721`로 전환했다.
  - sidebar primary navigation label을 `홈`, `문서`, `지식 지도`, `캔버스`, `첨부 파일`, `백업과 복원`으로 고정했다.
  - topbar search placeholder를 `문서와 첨부 파일 검색`으로 고정했다.
  - 백업 route heading도 `백업과 복원`으로 맞췄다.
  - CSS palette와 Noto Sans KR font family를 Penpot `20260721` 기준으로 전환했다.
- [x] 생성하거나 수정한 파일:
  - `apps/desktop/src/ko_kr_catalog.ts`
  - `apps/desktop/src/react_workspace_shell.ts`
  - `apps/desktop/src/react_backup_recovery.ts`
  - `apps/desktop/src/current_requirement_evidence_catalog.ts`
  - `apps/desktop/public/styles.css`
  - `apps/desktop/tests/workspace_shell_contract_tests.ts`
  - `apps/desktop/tests/react_workspace_shell_tests.ts`
  - `apps/desktop/tests/ko_kr_catalog_tests.ts`
  - `apps/desktop/tests/desktop_react_home_render_tests.ts`
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts`
  - `apps/desktop/tests/desktop_react_navigator_render_tests.ts`
  - `apps/desktop/tests/desktop_backup_recovery_surface_tests.ts`
  - `.tasks/task002.md`
- [x] 실행한 테스트 명령과 결과:
  - `node --test --experimental-strip-types apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/react_workspace_shell_tests.ts apps/desktop/tests/ko_kr_catalog_tests.ts apps/desktop/tests/desktop_react_home_render_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts apps/desktop/tests/desktop_react_navigator_render_tests.ts apps/desktop/tests/desktop_backup_recovery_surface_tests.ts apps/desktop/tests/penpot_20260721_design_contract_tests.ts`
  - 결과: 103개 테스트 통과, 실패 0.
- [x] 검증한 항목:
  - Search는 primary sidebar navigation에 없다.
  - topbar search는 input으로 유지된다.
  - 공통 shell이 `penpot-20260721`을 노출한다.
  - `백업 및 복원`, `검색어를 입력하세요`는 user-facing positive expectation에서 제거되었다.
  - 내부 ID/path/Git 용어 노출을 추가하지 않았다.
- [x] 남은 위험 요소:
  - CSS root typography exact-match는 별도 Task 003에서 고정해야 한다.
  - 실제 Penpot screenshot 대비 visual gate는 아직 없다.
- [x] 후속 태스크에서 이어받아야 할 내용:
  - Task 003은 `shared_shell_visual_contract_tests.ts`에 Penpot `20260721` CSS root token exact-match gate를 추가하고 통과시켜야 한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] 남은 목표는 Phase 2 exact token gate, Home, Document, Search overlay, Graph, Canvas, Attachments, Backup, visual packaged verification이다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업은 Phase 2의 CSS root token exact-match gate다.
- [x] 다음 태스크는 기능 2~3개 단위를 넘지 않도록 CSS contract test와 root token 보정으로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크는 `AGENTS.md` 원칙과 충돌하지 않는다.
- [x] 다음 태스크 파일명은 `.tasks/task003.md`다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
