# Task 013. Remove Legacy React WYSIWYG Dead Code

## 1. Task Purpose

- [x] default document surface에서 더 이상 사용하지 않는 legacy React WYSIWYG renderer와 patch helper import를 제거한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 6의 legacy viewer/editor split 제거에 기여한다.
- [x] 완료 후 `react_document_authoring_workbench.ts`는 Milkdown surface와 CodeMirror source modal만 authoring editor surface로 유지한다.

## 2. Current Context

- [x] Milkdown surface가 default document editor/viewer로 전환되었다.
- [x] legacy `renderWysiwygBlock` 계열 함수는 default path에서 호출되지 않지만 파일에 남아 있었다.
- [x] 기존 테스트 일부가 legacy WYSIWYG sync helper 존재를 요구하고 있어 Phase 6 기준과 충돌했다.

## 3. Scope

### Included

- [x] `react_document_authoring_workbench.ts`의 legacy WYSIWYG imports를 제거한다.
- [x] `renderWysiwyg*`, `toggleWysiwyg*`, `editWysiwyg*`, `applyGuardedWysiwygPatch` dead code를 제거한다.
- [x] source scan tests를 Milkdown-only default surface 기준으로 갱신한다.

### Excluded

- [x] `packages/editor`의 pure WYSIWYG parser tests 제거는 후속 태스크로 넘긴다.
- [x] README/PROJECT/AGENTS 문서 업데이트는 후속 태스크로 넘긴다.
- [x] packaged visual smoke 변경은 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] legacy WYSIWYG source dependency를 제거한다.
- [x] 입력은 desktop authoring source file이다.
- [x] 성공 조건은 `applyWysiwyg`, `renderWysiwyg`, `data-wysiwyg`가 source에 남지 않는 것이다.
- [x] 실패 조건은 default path에 legacy editor surface가 남는 것이다.

### Functional Unit 2

- [x] 테스트를 Phase 6 기준으로 갱신한다.
- [x] 입력은 existing authoring source scan tests다.
- [x] 성공 조건은 Milkdown surface와 CodeMirror source modal만 검증하는 것이다.
- [x] 실패 조건은 legacy helper 존재를 요구하는 테스트가 남는 것이다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop React presentation source와 tests다.
- [x] Domain/usecase/storage/Rust/Tauri는 변경하지 않는다.
- [x] `packages/editor` pure helpers는 이번 태스크에서 삭제하지 않는다.
- [x] 기능 변경이 아니라 dead code cleanup으로 제한한다.

## 6. Configuration Rules

- [x] hidden legacy provider switch를 추가하지 않는다.
- [x] rollback provider 설정을 추가하지 않는다.
- [x] 외부 설정 파일을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크에서는 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] 이 태스크에서는 Field Debug Log를 추가하지 않는다.

### Development Log

- [x] 이 태스크에서는 Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] legacy WYSIWYG patch state를 제거한다.
- [x] Milkdown lifecycle state와 source modal session만 유지한다.

## 9. TDD Plan

- [x] source scan test를 legacy absence 기준으로 먼저 변경한다.
- [x] 실패하는 테스트를 확인한다.
- [x] dead code를 제거한다.
- [x] 관련 테스트 묶음을 실행한다.

## 10. Implementation Checklist

- [x] 테스트를 먼저 변경한다.
- [x] 실패하는 테스트를 확인한다.
- [x] legacy imports와 functions를 제거한다.
- [x] default surface markup 테스트가 유지되는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] authoring source에 legacy WYSIWYG renderer가 남지 않는다.
- [x] default UI는 Milkdown surface다.
- [x] source modal은 CodeMirror plain text로 유지된다.
- [x] 테스트가 모두 통과한다.
- [x] 로그/설정 변경이 없다.

## 12. Completion Report

- [x] 수행한 변경 사항: desktop authoring React source에서 legacy WYSIWYG renderer imports/functions와 `mode-wysiwyg` class를 제거했다.
- [x] 수정한 파일: `apps/desktop/src/react_document_authoring_workbench.ts`, `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`, `.tasks/task013.md`.
- [x] 실행한 테스트: `node --experimental-strip-types --test apps/desktop/tests/desktop_milkdown_runtime_mount_tests.ts apps/desktop/tests/react_milkdown_document_surface_tests.ts apps/desktop/tests/desktop_milkdown_skeleton_tests.ts apps/desktop/tests/milkdown_markdown_roundtrip_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_editor_surface_boundary_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts` 통과, 88 tests pass.
- [x] 남은 위험 요소: `packages/editor`의 legacy-named pure helper는 compatibility tests와 함께 남아 있다. 삭제 여부는 별도 태스크에서 호출자/문서 영향 확인 후 결정해야 한다.
- [x] 후속 태스크에서 이어받을 내용: README/PROJECT/AGENTS/MD-RESEARCH를 Milkdown 기본 surface 구현 상태로 업데이트해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 완전히 도달하지 않았다.
- [x] 다음 우선순위 작업은 주요 문서와 실행 증거 업데이트다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
