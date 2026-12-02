# Task 020. Map Cabinet Toolbar Commands to Crepe Runtime

## 1. Task Purpose

- [x] Cabinet document toolbar commands를 Crepe runtime command dispatch로 연결한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 12의 playground-like authoring fidelity와 Phase 10 default switch 후속 안정화에 기여한다.
- [x] 완료 후 Crepe adapter는 heading, bold, italic, link, list, checklist, table 명령을 explicit command map으로 가진다.

## 2. Current Context

- [x] task018에서 default document surface가 Crepe-backed adapter로 전환되었다.
- [x] task019에서 Crepe theme CSS가 dist stylesheet에 bundle되었다.
- [x] 현재 Crepe adapter의 `executeFormattingCommand`는 fallback만 반환한다.
- [x] 이번 태스크는 CodeMirror raw source modal과 storage path를 변경하지 않고 Crepe command dispatch만 보강한다.

## 3. Scope

### Included

- [x] Crepe adapter에 지원 toolbar command 목록을 명시한다.
- [x] Crepe adapter가 ready 상태에서 Milkdown command를 dispatch하도록 구현한다.
- [x] idle/failed/destroyed 상태는 fallback/rejected path를 유지한다.

### Excluded

- [x] Crepe custom toolbar UI를 새로 만들지 않는다.
- [x] Crepe CSS 추가 조정은 이번 태스크에서 다루지 않는다.
- [x] GUI manual command verification은 후속 태스크로 남긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 기능: supported command inventory를 정의한다.
- [x] 입력: Cabinet toolbar command names.
- [x] 출력: immutable supported Crepe command list.
- [x] 성공 조건: heading, bold, italic, link, list, checklist, table이 모두 포함된다.
- [x] 실패 조건: toolbar에 있는 명령이 adapter command inventory에서 누락된다.

### Functional Unit 2

- [x] 기능: ready Crepe editor에 command를 dispatch한다.
- [x] 입력: Crepe editor instance and command.
- [x] 출력: `Handled`, `FallbackRequired` 또는 `Rejected`.
- [x] 성공 조건: command dispatch code uses Milkdown command keys or explicit Markdown insert fallback.
- [x] 실패 조건: ready state에서도 모든 명령이 unconditional fallback으로 끝난다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop Crepe adapter and tests only다.
- [x] React workbench, domain, usecase, storage, Rust는 변경하지 않는다.
- [x] Command dispatch remains behind `DocumentEditorSurfaceAdapter.executeFormattingCommand`.

## 6. Configuration Rules

- [x] No env/config/runtime provider switch is added.
- [x] Supported command list is static source code, not external config.

## 7. Logging Requirements

### Product Log

- [x] Product Log 변경은 필요하지 않다.

### Field Debug Log

- [x] Field Debug Log 변경은 필요하지 않다.

### Development Log

- [x] Development Log 변경은 필요하지 않다.

## 8. State Machine Requirements

- [x] Existing Crepe lifecycle state remains the readiness guard.
- [x] Command dispatch does not add boolean mode flags.

## 9. TDD Plan

- [x] 실패하는 command inventory/source contract test를 먼저 작성한다.
- [x] Crepe adapter command map을 구현한다.
- [x] targeted tests와 full desktop Node tests를 실행한다.

## 10. Implementation Checklist

- [x] Crepe command test를 추가한다.
- [x] 테스트 실패를 확인한다.
- [x] Crepe command imports and dispatch helper를 구현한다.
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
- [x] 복잡한 흐름은 lifecycle readiness guard로 표현된다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - `SUPPORTED_CREPE_FORMATTING_COMMANDS`를 추가했다.
  - Crepe adapter가 heading, bold, italic, list, table command key를 dispatch하고 link/checklist는 explicit Markdown insert로 처리하도록 구현했다.
  - Ready 상태가 아니면 fallback, command failure는 rejected/export failure state로 처리한다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `.tasks/task020.md`
  - `apps/desktop/src/crepe_document_surface.ts`
  - `apps/desktop/tests/desktop_crepe_adapter_skeleton_tests.ts`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_crepe_adapter_skeleton_tests.ts`
    - implementation 전: missing export로 실패 확인.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_crepe_adapter_skeleton_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
    - 48 pass, 0 fail.
  - `node scripts/build_desktop_assets.mjs`
    - pass. `apps/desktop/dist` built.
- [x] 검증한 항목을 기록한다.
  - All Cabinet toolbar command names are present in the Crepe command inventory.
  - Crepe command implementation is not unconditional fallback.
  - React workbench command boundary remains unchanged.
- [x] 남은 위험 요소를 기록한다.
  - Manual GUI command verification remains required.
  - Crepe-specific command behavior may still differ from old Milkdown core command behavior in actual browser runtime.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Next task should update docs/plan status and define remaining GUI verification plus Cabinet syntax fidelity work.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 Crepe/playground-like 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 Cabinet syntax fidelity 또는 manual GUI verification을 다음 후보로 둔다.

## 14. Stop Conditions

- [ ] Crepe command dispatch requires exposing ProseMirror or Crepe runtime outside desktop adapter.
- [ ] Commands cannot be mapped without user-visible data loss risk.
