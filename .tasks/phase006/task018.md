# Task 018. Switch Default Document Surface to Crepe Runtime

## 1. Task Purpose

- [x] 기본 문서 surface가 low-level Milkdown core adapter가 아니라 Crepe-backed adapter를 사용하도록 전환한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 10 `Default Surface Switch to Crepe`에 기여한다.
- [x] 완료 후 사용자가 보는 기본 document editor host는 Crepe runtime marker를 가지며 CodeMirror `원문 편집` modal은 유지된다.

## 2. Current Context

- [x] task016에서 Crepe dependency와 license inventory를 추가했다.
- [x] task017에서 desktop-only Crepe adapter skeleton을 추가했다.
- [x] 현재 React workbench는 직접 low-level Milkdown core adapter factory를 사용한다.
- [x] 이번 태스크는 default adapter factory를 Crepe로 전환하되 React workbench가 `@milkdown/crepe`를 직접 import하지 않게 유지한다.

## 3. Scope

### Included

- [x] default editor surface factory를 추가하거나 갱신한다.
- [x] React workbench default adapter creation을 Crepe-backed adapter로 전환한다.
- [x] React surface markup에 stable runtime marker를 추가한다.
- [x] CodeMirror raw source modal coexistence를 테스트한다.

### Excluded

- [x] Crepe CSS/theme polish는 이번 태스크에서 다루지 않는다.
- [x] Crepe toolbar command mapping 완성은 후속 태스크로 남긴다.
- [x] Cabinet custom syntax ProseMirror node/plugin 구현은 후속 태스크로 남긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 기능: default document editor factory를 Crepe-backed adapter로 전환한다.
- [x] 입력: existing `MilkdownDocumentSurfaceAdapterOptions`.
- [x] 출력: `DocumentEditorSurfaceAdapter` contract-compatible Crepe adapter.
- [x] 성공 조건: workbench source does not import `@milkdown/crepe`, but rendered default surface has `data-editor-runtime="milkdown-crepe"`.
- [x] 실패 조건: React workbench imports Crepe directly or hidden runtime provider switch is added.

### Functional Unit 2

- [x] 기능: React document surface renders editor runtime marker.
- [x] 입력: adapter with runtime kind.
- [x] 출력: stable DOM marker.
- [x] 성공 조건: Crepe adapter renders `data-editor-runtime="milkdown-crepe"` and legacy low-level adapter can still render `milkdown-core` marker in isolated tests.
- [x] 실패 조건: UI cannot distinguish current runtime for verification.

### Functional Unit 3

- [x] 기능: source modal coexistence remains unchanged.
- [x] 입력: workbench with `plainTextEditorOpen: true`.
- [x] 출력: default surface and CodeMirror source modal markers in the same render tree.
- [x] 성공 조건: markup contains Crepe runtime surface and `data-editor-surface="plain-text"`.
- [x] 실패 조건: switching default adapter removes raw Markdown modal.

## 5. Architecture Notes

- [x] Crepe dependency remains in desktop adapter/factory boundary.
- [x] React workbench imports a local default factory, not `@milkdown/crepe`.
- [x] Domain/usecase/storage/Rust remain unchanged.
- [x] Markdown string remains canonical.
- [x] CodeMirror remains raw source modal only.

## 6. Configuration Rules

- [x] No environment variable or external config selects editor runtime.
- [x] No runtime toggle between low-level Milkdown and Crepe is added.
- [x] Crepe default is code-defined and bundled.

## 7. Logging Requirements

### Product Log

- [x] Product Log 변경은 필요하지 않다.

### Field Debug Log

- [x] Field Debug Log 변경은 필요하지 않다.

### Development Log

- [x] Development Log 변경은 필요하지 않다.

## 8. State Machine Requirements

- [x] Existing Crepe lifecycle state machine from task017 remains active.
- [x] Source conflict state remains governed by `DocumentMarkdownSession`.

## 9. TDD Plan

- [x] 실패하는 workbench Crepe runtime marker test를 먼저 작성한다.
- [x] 실패하는 source modal coexistence test를 먼저 작성한다.
- [x] default adapter factory를 구현한다.
- [x] workbench wiring을 factory로 교체한다.
- [x] targeted tests and asset build를 실행한다.

## 10. Implementation Checklist

- [x] Workbench/render tests를 Crepe default expectation으로 갱신한다.
- [x] 테스트 실패를 확인한다.
- [x] Crepe adapter가 current React surface capabilities를 모두 제공하도록 보강한다.
- [x] default factory를 추가한다.
- [x] workbench adapter creation을 factory로 교체한다.
- [x] runtime marker를 React surface에 추가한다.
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
- [x] 복잡한 흐름은 explicit lifecycle state로 표현된다.
- [x] 리팩터링과 기능 변경이 작고 리뷰 가능한 단위로 유지되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - React workbench가 low-level Milkdown core factory 대신 `createDefaultDocumentEditorSurfaceAdapter`를 사용하도록 전환했다.
  - Default factory는 Crepe-backed adapter를 반환한다.
  - React document surface에 `data-editor-runtime` marker를 추가했다.
  - Crepe adapter에 Cabinet syntax presentation/action/recovery capability를 추가해 기존 React surface contract를 만족시켰다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `.tasks/task018.md`
  - `apps/desktop/src/document_editor_surface_factory.ts`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `apps/desktop/src/react_milkdown_document_surface.ts`
  - `apps/desktop/src/milkdown_document_surface.ts`
  - `apps/desktop/src/crepe_document_surface.ts`
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
    - implementation 전: Crepe runtime marker missing으로 3 fail 확인.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/react_milkdown_document_surface_tests.ts apps/desktop/tests/desktop_crepe_adapter_skeleton_tests.ts apps/desktop/tests/desktop_milkdown_skeleton_tests.ts apps/desktop/tests/desktop_editor_surface_boundary_tests.ts`
    - 64 pass, 0 fail.
  - `node scripts/build_desktop_assets.mjs`
    - pass. `apps/desktop/dist` built.
- [x] 검증한 항목을 기록한다.
  - Rendered default document surface has `data-editor-runtime="milkdown-crepe"`.
  - CodeMirror raw source modal remains `data-editor-surface="plain-text"`.
  - React workbench does not import `@milkdown/crepe` directly.
  - No env/config/runtime provider switch was added.
- [x] 남은 위험 요소를 기록한다.
  - Crepe CSS/theme is not imported yet, so visual fidelity to Milkdown playground remains incomplete.
  - Formatting command mapping currently falls back through the existing callback path.
  - Manual GUI verification is still required.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Next task must bundle Crepe theme CSS and add visual/runtime markers that prove playground-like authoring resources are present.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 Crepe/playground-like 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 다음 우선순위가 Crepe CSS/theme and playground fidelity인지 확인한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.

## 14. Stop Conditions

- [ ] Crepe adapter cannot provide current React surface capabilities without leaking runtime types.
- [ ] CodeMirror source modal breaks during default switch.
- [ ] Targeted tests fail for unrelated existing regressions.
