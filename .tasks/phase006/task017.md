# Task 017. Crepe Adapter Skeleton

## 1. Task Purpose

- [x] Crepe runtime을 desktop-only adapter 뒤에 배치하는 skeleton을 구현한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 9 `Crepe Adapter Skeleton`에 기여한다.
- [x] 완료 후 production workbench 전환 없이 Crepe mount/update/export/destroy lifecycle을 테스트 가능한 코드로 보유한다.

## 2. Current Context

- [x] task016에서 `@milkdown/crepe@7.21.3` 의존성과 README license inventory를 추가했다.
- [x] 현재 default document surface는 low-level Milkdown core adapter를 사용한다.
- [x] 설치된 Crepe API는 `Crepe`, `CrepeFeature`, `create`, `destroy`, `setReadonly`, `getMarkdown`, `on(listener)`를 제공한다.
- [x] 이번 태스크는 Crepe adapter를 만들되 아직 user-visible default switch는 수행하지 않는다.

## 3. Scope

### Included

- [x] `crepe_document_surface.ts` 또는 equivalent desktop adapter 파일을 추가한다.
- [x] Crepe lifecycle transition을 explicit state로 테스트한다.
- [x] Crepe adapter import boundary를 테스트한다.
- [x] Crepe adapter가 `DocumentEditorSurfaceAdapter` contract를 만족하도록 한다.

### Excluded

- [x] React workbench default adapter를 Crepe로 전환하지 않는다.
- [x] Crepe CSS/theme를 product UI에 적용하지 않는다.
- [x] Cabinet wikilink/asset custom node plugin을 구현하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 기능: Crepe lifecycle state transition function을 정의한다.
- [x] 입력: current lifecycle state and event.
- [x] 출력: next lifecycle state.
- [x] 성공 조건: `Idle -> Mounting -> Ready -> Updating -> Ready -> Destroyed`와 failure path가 결정적으로 동작한다.
- [x] 실패 조건: destroyed adapter가 다시 ready로 전이되거나 failed state가 성공으로 오인된다.

### Functional Unit 2

- [x] 기능: Crepe adapter skeleton을 `DocumentEditorSurfaceAdapter` contract 뒤에 구현한다.
- [x] 입력: Markdown body, revision, readOnly, onMarkdownChange callback.
- [x] 출력: mount/update/export/focus/destroy methods.
- [x] 성공 조건: adapter creation without DOM succeeds, lifecycle is idempotent, export fallback returns current Markdown when not mounted.
- [x] 실패 조건: adapter creation imports Crepe outside desktop files or needs hidden config/env access.

### Functional Unit 3

- [x] 기능: Crepe runtime import boundary를 테스트한다.
- [x] 입력: desktop adapter source and core packages.
- [x] 출력: tests proving Crepe imports stay in desktop adapter file.
- [x] 성공 조건: `packages/editor`, `packages/ui`, React workbench, session model do not import `@milkdown/crepe` or ProseMirror runtime.
- [x] 실패 조건: Crepe types leak into common packages or usecase/storage paths.

## 5. Architecture Notes

- [x] 변경 계층은 desktop presentation adapter and tests only다.
- [x] Domain/usecase/storage/Rust는 변경하지 않는다.
- [x] React workbench는 아직 변경하지 않는다.
- [x] Crepe implementation remains behind `DocumentEditorSurfaceAdapter`.
- [x] Markdown source string remains canonical.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 환경 변수나 외부 config file을 추가하지 않는다.
- [x] Crepe feature flags는 adapter constructor 내부의 explicit static value로만 시작한다.
- [x] 런타임 중간 editor provider switch를 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log 변경은 필요하지 않다.

### Field Debug Log

- [x] Field Debug Log 변경은 필요하지 않다.

### Development Log

- [x] Development Log 변경은 필요하지 않다.

## 8. State Machine Requirements

- [x] Crepe lifecycle state machine을 명시적으로 정의한다.
- [x] 상태는 최소 `Idle`, `Mounting`, `Ready`, `Updating`, `Failed`, `Destroyed`를 사용한다.
- [x] 이벤트는 최소 `MountRequested`, `MountSucceeded`, `MountFailed`, `ExternalBodyReceived`, `UpdateApplied`, `DestroyRequested`를 사용한다.
- [x] failure and destroyed path를 테스트한다.

## 9. TDD Plan

- [x] 실패하는 Crepe adapter lifecycle test를 먼저 작성한다.
- [x] 실패하는 Crepe import boundary test를 먼저 작성한다.
- [x] 최소 adapter skeleton을 구현한다.
- [x] tests pass 후 중복과 naming을 정리한다.
- [x] desktop asset build를 실행한다.

## 10. Implementation Checklist

- [x] Crepe skeleton tests를 추가한다.
- [x] 테스트 실패를 확인한다.
- [x] Crepe adapter skeleton을 구현한다.
- [x] import boundary를 확인한다.
- [x] targeted tests를 실행한다.
- [x] desktop asset build를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책 변경이 없으며 로그 분리 원칙을 위반하지 않는다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] Crepe lifecycle is explicit state transition, not boolean flag combinations.
- [x] 리팩터링과 기능 변경이 작고 리뷰 가능한 단위로 유지되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - `apps/desktop/src/crepe_document_surface.ts`를 추가했다.
  - Crepe adapter lifecycle transition과 mount/update/export/destroy skeleton을 구현했다.
  - Crepe import boundary test를 추가했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `.tasks/task017.md`
  - `apps/desktop/src/crepe_document_surface.ts`
  - `apps/desktop/tests/desktop_crepe_adapter_skeleton_tests.ts`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_crepe_adapter_skeleton_tests.ts`
    - implementation 전: module not found로 실패 확인.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_crepe_adapter_skeleton_tests.ts apps/desktop/tests/desktop_milkdown_skeleton_tests.ts`
    - 9 pass, 0 fail.
  - `node scripts/build_desktop_assets.mjs`
    - pass. `apps/desktop/dist` built.
- [x] 검증한 항목을 기록한다.
  - Crepe imports stay inside desktop adapter source.
  - Workbench, session, `packages/editor`, `packages/ui` do not import Crepe.
  - Adapter can be constructed and used for fallback export before DOM mount.
- [x] 남은 위험 요소를 기록한다.
  - Crepe adapter is not wired into default workbench yet.
  - Crepe CSS/theme is not loaded.
  - Formatting command mapping still returns fallback and must be implemented or routed explicitly in the default switch task.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Next task should switch the default workbench factory to Crepe and add stable runtime markers without exposing Crepe types to React workbench.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 Crepe/playground-like 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 다음 우선순위를 정리한다.
- [x] 다음 우선순위가 default surface switch인지 확인한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.

## 14. Stop Conditions

- [ ] Installed Crepe API cannot be used without changing common/domain/usecase boundaries.
- [ ] Crepe adapter cannot be tested with current DOM harness.
- [ ] Targeted tests fail for reasons outside this task scope.
