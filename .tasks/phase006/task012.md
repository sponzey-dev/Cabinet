# Task 012. Milkdown Export Failure Recovery Banner

## 1. Task Purpose

- [x] Milkdown Markdown export 실패를 사용자에게 안전하게 표시한다.
- [x] export 실패 시 raw Markdown, document id, file path, internal error를 노출하지 않고 `원문 편집` 복구 경로를 제공한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 Milkdown save/export failure user-facing recovery banner 항목에 기여한다.

## 2. Current Context

- [x] Task 009에서 Milkdown export API가 추가되었다.
- [x] Task 011에서 formatting command가 export 결과를 body callback으로 전달한다.
- [x] export 실패 상태를 React surface가 표시할 contract를 추가했다.
- [x] 저장 계층은 Markdown body string을 canonical으로 유지하므로 실패한 export를 저장 성공으로 취급하면 안 된다.

## 3. Scope

### Included

- [x] adapter에 export status와 stable error code를 추가한다.
- [x] React Milkdown surface에 export failure banner를 추가한다.
- [x] banner에는 `원문 편집` 복구 버튼을 제공한다.

### Excluded

- [x] 실제 저장 controller 변경은 후속 태스크로 넘긴다.
- [x] detailed merge/conflict UI는 후속 태스크로 넘긴다.
- [x] Product Log 추가는 저장 차단 경로가 구현될 때 별도 태스크로 다룬다.

## 4. Functional Units

### Functional Unit 1

- [x] export 상태 contract를 정의한다.
- [x] 입력은 adapter export 또는 command execution 결과다.
- [x] 출력은 `NotRequested`, `Succeeded`, `Failed`와 stable error code다.
- [x] 실패 조건은 internal exception message가 UI에 표시되는 것이다.

### Functional Unit 2

- [x] React recovery banner를 렌더링한다.
- [x] 입력은 `adapter.lastExportStatus === "Failed"`다.
- [x] 성공 조건은 안전한 Korean copy와 `원문 편집` button이 나타나는 것이다.
- [x] 실패 조건은 document id, file path, raw Markdown source가 banner에 노출되는 것이다.

### Functional Unit 3

- [x] recovery button이 source editor open action으로 연결된다.
- [x] 입력은 button click이다.
- [x] 성공 조건은 adapter recovery action이 source editor callback을 호출하는 것이다.
- [x] 실패 조건은 source recovery가 storage/write path를 직접 호출하는 것이다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop presentation adapter와 React surface다.
- [x] Domain/usecase/storage/Rust/Tauri는 변경하지 않는다.
- [x] Milkdown runtime exception은 adapter 안에서 stable result로 변환한다.
- [x] UI는 stable state만 표시하고 raw exception을 표시하지 않는다.

## 6. Configuration Rules

- [x] export failure recovery를 환경 변수나 외부 설정으로 전환하지 않는다.
- [x] source recovery action은 explicit adapter callback으로만 연결한다.
- [x] 런타임 중간 설정 변경 API를 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크에서는 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] 이 태스크에서는 Field Debug Log를 추가하지 않는다.

### Development Log

- [x] 이 태스크에서는 Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] export status는 `NotRequested -> Succeeded` 또는 `NotRequested/Succeeded -> Failed`로 표현한다.
- [x] Failed 상태는 저장 성공으로 표시하지 않는다.
- [x] 복잡한 상태머신은 저장 차단 경로 태스크에서 다룬다.

## 9. TDD Plan

- [x] React banner source-safety test를 먼저 작성한다.
- [x] recovery button adapter delegation test를 작성한다.
- [x] adapter export status contract를 adapter 구현과 React fake contract로 고정했다.
- [x] 관련 테스트 묶음을 실행한다.

## 10. Implementation Checklist

- [x] 테스트를 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] raw source/internal id/file path 노출이 없는지 확인한다.
- [x] 로그를 추가하지 않았는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] export failure banner가 안전하게 표시된다.
- [x] recovery button이 source editor action으로 연결된다.
- [x] 테스트가 모두 통과한다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 로그 정책 위반 로그가 추가되지 않았다.

## 12. Completion Report

- [x] 수행한 변경 사항: adapter에 `lastExportStatus`, `lastExportErrorCode`, `openSourceEditorForRecovery`를 추가하고 React surface에 safe recovery banner를 추가했다.
- [x] 수정한 파일: `apps/desktop/src/milkdown_document_surface.ts`, `apps/desktop/src/react_milkdown_document_surface.ts`, `apps/desktop/tests/react_milkdown_document_surface_tests.ts`, `.tasks/task012.md`.
- [x] 실행한 테스트: `node --experimental-strip-types --test apps/desktop/tests/desktop_milkdown_runtime_mount_tests.ts apps/desktop/tests/react_milkdown_document_surface_tests.ts apps/desktop/tests/desktop_milkdown_skeleton_tests.ts apps/desktop/tests/milkdown_markdown_roundtrip_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_editor_surface_boundary_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts` 통과, 75 tests pass.
- [x] 남은 위험 요소: 저장 controller가 export failed 상태를 직접 읽어 저장 차단까지 수행하는 경로는 아직 없다.
- [x] 후속 태스크에서 이어받을 내용: Phase 5 핵심 기능은 대부분 구현되었고, Phase 6 legacy renderer cleanup과 문서 업데이트가 필요하다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 완전히 도달하지 않았다.
- [x] 다음 우선순위 작업은 Phase 6 legacy viewer/editor split 제거와 문서 업데이트다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
