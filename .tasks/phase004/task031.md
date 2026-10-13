# Task 031. Backup 화면의 Search route 주입 제거와 shell 계약 정렬

## 1. Task Purpose

- [x] 이 태스크의 목적은 Backup and Restore 화면이 sidebar Search route를 내부 route 목록에 포함하지 않도록 정리하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 2 `Design Tokens and Shared Workspace Shell`, Phase 5 `Global Search / One Entry Point`, Phase 9 `Backup and Restore / Guided Safety`에 기여한다.
- [x] 완료 후 Backup 화면은 다른 route와 동일하게 Search를 상단 global search overlay로만 다루고, primary navigation에는 포함하지 않는다.

## 2. Current Context

- [x] `workspace_shell_contract.ts`는 `Search`를 global tool route로 분리하고 `WORKSPACE_SHELL_PRIMARY_ROUTES`를 제공한다.
- [x] `react_backup_recovery.ts`는 아직 `shellRoutes` local constant에 `Search`를 포함한다.
- [x] 실제 shell model이 Search를 필터링하더라도 Backup 화면 구현이 phase 목표와 다른 route source를 유지하고 있다.
- [x] 이 태스크는 user-facing backup 기능 변경이 아니라 shared shell 계약 정리다.

## 3. Scope

### Included

- [x] Backup React surface가 `WORKSPACE_SHELL_PRIMARY_ROUTES`를 사용하게 변경한다.
- [x] Backup source가 local Search route array를 만들지 않는 source-level contract test를 추가한다.
- [x] Backup render가 `navigate-search`를 노출하지 않고 상단 global search entry를 유지하는지 검증한다.

### Excluded

- [x] Backup create/restore usecase 또는 transport는 변경하지 않는다.
- [x] Backup manifest presentation과 catalog pagination은 변경하지 않는다.
- [x] Global search overlay 동작 자체는 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: Backup 화면의 available actions를 shared primary route constant로 통일한다.
- [x] 입력: `createDesktopBackupRecoveryElement` snapshot/callbacks.
- [x] 출력: `createWorkspaceShellModel`에 전달되는 primary navigation route list.
- [x] 성공 조건: Backup source에 `["Home", "Search", ...]` local route list가 없다.
- [x] 실패 조건: Backup surface가 Search를 primary navigation 후보로 직접 주입한다.

### Functional Unit 2

- [x] 구현할 기능: Backup 화면에서 global search는 topbar input으로만 노출된다.
- [x] 입력: idle backup snapshot.
- [x] 출력: static markup.
- [x] 성공 조건: `navigate-search`는 없고 `workspace-search-input`은 있다.
- [x] 실패 조건: sidebar Search button 또는 active Search nav state가 렌더링된다.

## 5. Architecture Notes

- [x] 변경 계층은 React presentation layer와 shell contract 사용부에 한정한다.
- [x] 도메인, 유스케이스, 인프라, Tauri transport는 변경하지 않는다.
- [x] Search overlay callback은 유지하되 route action으로 Search를 primary navigation처럼 넘기지 않는다.
- [x] 외부 I/O 접근은 없다.

## 6. Configuration Rules

- [x] 새 설정 파일이나 환경 값을 추가하지 않는다.
- [x] route 목록을 runtime environment로 바꾸지 않는다.
- [x] shared route contract를 import해 명시적으로 사용한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Development Log는 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] global search overlay state machine에는 영향을 주지 않는다.

## 9. TDD Plan

- [x] Backup source가 local Search route array를 사용하지 않는 실패 테스트를 먼저 작성한다.
- [x] Backup render에서 Search sidebar action이 없고 topbar search input이 있는지 검증한다.
- [x] 테스트를 통과하는 최소 구현으로 shared primary route constant를 사용한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `react_backup_recovery.ts`에서 local `shellRoutes`를 제거한다.
- [x] `WORKSPACE_SHELL_PRIMARY_ROUTES`를 사용하도록 변경한다.
- [x] 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책과 충돌하는 새 로그가 없다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름을 flag 조합으로 만들지 않았다.
- [x] Tidy First 성격의 shell route 정리로 범위를 제한했다.

## 12. Completion Report

- [x] 수행한 변경 사항: Backup 화면의 available route list를 shared primary route constant로 교체했다.
- [x] 생성하거나 수정한 파일: `.tasks/task031.md`, `apps/desktop/tests/desktop_backup_recovery_surface_tests.ts`, `apps/desktop/src/react_backup_recovery.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_backup_recovery_surface_tests.ts apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/react_workspace_shell_tests.ts` 통과.
- [x] 검증한 항목: Backup source의 Search primary route 주입 제거, Backup render의 topbar global search 유지, sidebar Search 비노출.
- [x] 남은 위험 요소: Backup 화면의 Penpot 20260721 전체 layout fidelity와 visual evidence는 후속 태스크에서 계속 확인해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용: Backup restore preview/apply guided safety와 visual gate가 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 Backup guided safety, shared interaction/accessibility, visual fidelity gate다.
- [x] 다음 우선순위는 Backup restore confirmation의 visible copy와 path/internal exposure audit 강화다.
- [x] 다음 태스크는 기능 2~3개 단위를 넘지 않도록 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
