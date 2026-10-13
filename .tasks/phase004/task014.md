# Task 014. Cmd+K 및 검색 Focus Overlay Open 연결

## 1. Task Purpose

- [x] `Cmd+K`와 상단 검색 입력 focus가 단순 input focus에 머물지 않고 global search overlay lifecycle의 `OpenRequested` 흐름을 사용하도록 연결한다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point` 중 상단 검색과 `Cmd+K`가 단일 overlay 진입점이 되어야 한다는 목표에 기여한다.
- [x] 완료 후 빈 검색어는 검색 실행으로 오인되지 않고 overlay open 상태를 만들며, 실제 query submit은 기존 `openNavigator(query)` 흐름으로 분리된다.

## 2. Current Context

- [x] Task 013에서 query submit, result reconciliation, escape, result open 흐름이 overlay lifecycle에 연결되었다.
- [x] `Cmd+K`는 여전히 topbar input focus만 수행했고, focus 자체가 overlay open route/lifecycle을 만들지 않았다.
- [x] 공통 shell에는 search submit과 escape callback은 있었지만 focus/open callback 경계가 없었다.
- [x] 이번 태스크는 Search route 제거를 완료하지 않고, 현재 구현의 Navigator surface를 overlay route host로 사용한다.

## 3. Scope

### Included

- [x] `WorkspaceShellElementOptions`에 `onSearchOpen` callback을 추가한다.
- [x] topbar search input focus가 `onSearchOpen`을 호출하도록 한다.
- [x] desktop entry에 `openGlobalSearchOverlay` helper를 추가하고 `Cmd+K`, Home, Navigator, Document, Graph, Canvas, Assets, Backup shell callbacks에 연결한다.

### Excluded

- [x] full-screen focus trap 구현은 이번 태스크에서 다루지 않는다.
- [x] document/asset mixed global result model은 후속 태스크로 넘긴다.
- [x] Search route의 내부 host 제거 또는 URL 없는 overlay 전환은 후속 구조 정리로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 공통 shell에 search open callback boundary를 추가한다.
- [x] 입력은 input focus event다.
- [x] 출력은 `options.onSearchOpen?.()` 호출이다.
- [x] 실패 조건은 focus가 submit search를 직접 호출하거나 query mutation을 수행하는 경우다.

### Functional Unit 2

- [x] desktop entry에 빈 검색 overlay open helper를 추가한다.
- [x] 입력은 현재 route와 selection context다.
- [x] 출력은 Search surface route 요청, lifecycle `OpenRequested`, navigator loading model 초기화다.
- [x] 실패 조건은 query 없이 검색 실행 intent를 만들거나 dirty route blocker를 우회하는 경우다.

### Functional Unit 3

- [x] `Cmd+K`와 route별 shell callback이 같은 helper를 사용한다.
- [x] 입력은 keyboard shortcut 또는 search input focus다.
- [x] 출력은 global overlay open과 topbar search input focus다.
- [x] 실패 조건은 route별로 다른 검색 open behavior가 생기는 경우다.

## 5. Architecture Notes

- [x] shell component는 overlay 구현을 알지 않고 callback boundary만 호출한다.
- [x] desktop entry는 route/controller/lifecycle orchestration을 담당한다.
- [x] 도메인, 유스케이스, 인프라 계층은 변경하지 않는다.
- [x] 외부 시스템 접근은 기존 navigator transport를 통해서만 발생한다.
- [x] Search submit과 Search open은 별도 callback으로 분리한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] workspace id와 route context는 기존 bootstrap/runtime state에서 명시적으로 전달한다.
- [x] 프로세스 중간 설정 삽입 또는 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 사용자 영향이 있는 검색 실패 로그는 후속 logging boundary 정리에서 다룬다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 필요 시 후속 태스크에서 search overlay from/to state와 result count만 마스킹해 기록한다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] focus/shortcut open은 `OpenRequested` event를 사용한다.
- [x] 빈 query open은 `Open` 상태를 만들고 `RunSearch` side effect를 만들지 않는다.
- [x] 실제 route 전환이 성공한 뒤 lifecycle state와 ref를 반영한다.
- [x] dirty document blocker가 route transition을 막으면 overlay state를 commit하지 않는다.

## 9. TDD Plan

- [x] shell source test에 `onSearchOpen`과 focus callback 검증을 먼저 추가한다.
- [x] desktop entry source test에 `openGlobalSearchOverlay`, Search route open, `Cmd+K` helper 호출, navigator loading model 검증을 먼저 추가한다.
- [x] 실패 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 관련 shell/entry tests를 실행한다.

## 10. Implementation Checklist

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] `react_workspace_shell.ts`에 `onSearchOpen` option과 input focus handler를 추가한다.
- [x] route factory callback interface와 shell call에 `onSearchOpen`을 전달한다.
- [x] `desktop_entry.ts`에 `openGlobalSearchOverlay` helper를 추가한다.
- [x] `Cmd+K` handler가 helper를 호출한 뒤 input focus를 수행하게 한다.
- [x] Home, Navigator, DocumentEmpty, Graph, Canvas, Assets, Backup, Authoring route callback에 helper를 연결한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책을 위반하는 새 로그가 없다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 검색 open 흐름이 명시적 lifecycle event로 표현되었다.
- [x] 리팩터링과 기능 변경을 작게 유지했다.

## 12. Completion Report

- [x] 수행한 변경 사항: 공통 shell search focus callback을 추가하고 desktop entry의 `openGlobalSearchOverlay`를 `Cmd+K` 및 모든 route shell에 연결했다.
- [x] 생성하거나 수정한 파일: `.tasks/task013.md`, `.tasks/task014.md`, `apps/desktop/src/react_workspace_shell.ts`, `apps/desktop/src/react_workspace_home.ts`, `apps/desktop/src/react_document_empty_state.ts`, `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/src/react_document_authoring_workbench.ts`, `apps/desktop/src/react_exploration_surfaces.ts`, `apps/desktop/src/react_backup_recovery.ts`, `apps/desktop/src/desktop_entry.ts`, `apps/desktop/tests/react_workspace_shell_tests.ts`, `apps/desktop/tests/desktop_entry_route_integration_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/react_workspace_shell_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts` 통과.
- [x] 검증한 항목: focus open callback, shortcut helper, Search route host open, navigator loading model, callback wiring.
- [x] 남은 위험 요소: overlay focus trap과 modal focus restoration은 아직 별도 interaction policy로 검증되지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용: search overlay focus trap, Escape close, result open 후 focus restoration을 shared interaction spec 기준으로 검증한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task015.md`로 결정한다.
- [x] 다음 태스크를 `task015.md`로 생성한다.
- [x] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
