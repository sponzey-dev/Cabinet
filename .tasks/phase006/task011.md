# Task 011. Milkdown Formatting Command Bridge

## 1. Task Purpose

- [x] toolbar formatting action을 Milkdown adapter command로 연결한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 formatting command bridge 항목에 기여한다.
- [x] 완료 후 mounted Milkdown surface에서는 toolbar가 Milkdown runtime을 우선 조작하고, unmounted/test path에서만 기존 callback fallback을 사용한다.

## 2. Current Context

- [x] Task 009에서 Milkdown runtime mount/export/update가 완료되었다.
- [x] Task 010에서 adapter remount와 source sync guard가 완료되었다.
- [x] 기존 toolbar는 `onFormatCommand` callback을 통해 source 문자열 변경으로 처리되었다.
- [x] Milkdown command bridge와 command 결과 contract를 추가했다.

## 3. Scope

### Included

- [x] `MilkdownDocumentSurfaceAdapter.executeFormattingCommand(command)`를 추가한다.
- [x] heading, bold, italic, list, table은 Milkdown command API로 실행한다.
- [x] link, checklist는 안전한 Markdown insertion fallback으로 실행한다.
- [x] workbench toolbar는 mounted adapter command를 우선 실행하고 실패 또는 unmounted 상태에서 기존 callback을 fallback으로 호출한다.

### Excluded

- [x] command palette, keyboard shortcut, bubble menu는 후속 태스크로 넘긴다.
- [x] table cell toolbar와 column/row editing은 후속 태스크로 넘긴다.
- [x] legacy WYSIWYG 함수 제거는 Phase 6로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] Milkdown adapter command result contract를 정의한다.
- [x] 입력은 `MarkdownFormattingCommand`다.
- [x] 출력은 `Handled`, `FallbackRequired`, `Rejected` 중 하나다.
- [x] 실패 조건은 unmounted/destroyed adapter에서 command가 성공으로 보고되는 것이다.

### Functional Unit 2

- [x] mounted Milkdown runtime에서 formatting command를 실행한다.
- [x] 입력은 toolbar command와 현재 editor selection이다.
- [x] 성공 조건은 Milkdown command 또는 Markdown insertion이 실행되고 export 가능한 Markdown body가 유지되는 것이다.
- [x] 실패 조건은 command 실행 중 Markdown source가 손상되거나 내부 exception이 UI 밖으로 전파되는 것이다.

### Functional Unit 3

- [x] workbench toolbar fallback 정책을 구현한다.
- [x] 입력은 toolbar button click이다.
- [x] 성공 조건은 mounted adapter가 처리하지 못할 때만 `callbacks.onFormatCommand`가 호출되는 것이다.
- [x] 실패 조건은 mounted adapter 처리와 fallback callback이 중복 실행되는 것이다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop presentation adapter와 React workbench다.
- [x] Milkdown command imports는 `milkdown_document_surface.ts`에만 둔다.
- [x] `MarkdownFormattingCommand` type은 runtime-independent editor package type을 사용한다.
- [x] Domain/usecase/storage/Rust/Tauri는 변경하지 않는다.

## 6. Configuration Rules

- [x] command provider를 환경 변수나 외부 설정으로 전환하지 않는다.
- [x] command fallback은 runtime state와 explicit callback 존재 여부로만 결정한다.
- [x] 런타임 중간 설정 변경 API를 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크에서는 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] 이 태스크에서는 Field Debug Log를 추가하지 않는다.

### Development Log

- [x] 이 태스크에서는 Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] command execution은 adapter lifecycle state에 의존한다.
- [x] command 실패는 명시적 result status로 반환한다.
- [x] 복잡한 command 상태머신은 아직 만들지 않는다.

## 9. TDD Plan

- [x] unmounted adapter command가 `FallbackRequired`를 반환하는 테스트를 먼저 작성한다.
- [x] mounted adapter table command가 Markdown table export를 만드는 테스트를 작성한다.
- [x] mounted adapter command 처리 시 workbench fallback callback이 중복 호출되지 않는 테스트를 작성한다.
- [x] 관련 테스트 묶음을 실행한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] Milkdown imports boundary를 확인한다.
- [x] toolbar fallback이 중복 실행되지 않는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] toolbar command bridge가 동작한다.
- [x] unmounted path는 기존 callback fallback을 유지한다.
- [x] 테스트가 모두 통과한다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 로그 정책 위반 로그가 추가되지 않았다.

## 12. Completion Report

- [x] 수행한 변경 사항: `executeFormattingCommand` adapter API를 추가하고 toolbar click dispatch가 Milkdown command를 우선 실행하도록 연결했다.
- [x] 수정한 파일: `apps/desktop/src/milkdown_document_surface.ts`, `apps/desktop/src/react_document_authoring_workbench.ts`, `apps/desktop/tests/desktop_milkdown_runtime_mount_tests.ts`, `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`, `apps/desktop/tests/react_milkdown_document_surface_tests.ts`, `.tasks/task011.md`.
- [x] 실행한 테스트: `node --experimental-strip-types --test apps/desktop/tests/desktop_milkdown_runtime_mount_tests.ts apps/desktop/tests/react_milkdown_document_surface_tests.ts apps/desktop/tests/desktop_milkdown_skeleton_tests.ts apps/desktop/tests/milkdown_markdown_roundtrip_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_editor_surface_boundary_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts` 통과, 74 tests pass.
- [x] 남은 위험 요소: 실제 user edit transaction listener 검증, export failure recovery banner, legacy renderer 제거가 남아 있다.
- [x] 후속 태스크에서 이어받을 내용: adapter command는 mounted runtime이 없으면 fallback required를 반환하므로 packaged/static tests는 기존 fallback callback 경로를 사용한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았다.
- [x] 다음 우선순위 작업은 export failure recovery와 source conflict UI 중 하나다. Phase 5 완료를 위해 먼저 export failure recovery banner를 구현한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
