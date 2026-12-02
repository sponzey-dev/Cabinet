# Task 013. Remove Stale Desktop Legacy Editor Mode Contract

## 1. Task Purpose

- [x] 이 태스크의 목적은 Task 012 이후 더 이상 사용하지 않는 desktop-level `source/split/preview` viewMode state, callback, manifest action을 제거하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 1의 mode contract 정리와 Tidy First 목표에 기여한다.
- [x] 이 태스크 완료 후 desktop authoring UI 계약은 WYSIWYG default와 plain text modal source entry만 요구해야 한다.

## 2. Current Context

- [x] Task 012에서 primary authoring workspace는 WYSIWYG-only로 전환되었다.
- [x] `desktop_entry.ts`에는 아직 `editorViewMode` state와 `setEditorViewMode` callback wiring이 남아 있다.
- [x] `react_document_authoring_workbench.ts`에는 더 이상 렌더에서 쓰지 않는 `viewMode`, `onMode`, Markdown preview import/helper가 남아 있다.
- [x] action manifest와 packaged smoke required action list에 `authoring-mode-source/split/preview`가 남아 있다.

## 3. Scope

### Included

- [x] desktop React authoring workbench에서 unused `viewMode` option/prop/callback 계약을 제거한다.
- [x] desktop entry에서 unused `editorViewMode` state와 setter wiring을 제거한다.
- [x] desktop action manifest와 packaged smoke required actions에서 legacy authoring mode actions를 제거한다.

### Excluded

- [x] `packages/ui`의 standalone `DocumentEditorViewMode` model 제거는 이번 태스크에서 하지 않는다.
- [x] CodeMirror runtime adapter 제거는 이번 태스크에서 하지 않는다.
- [x] plain text modal 기능 변경은 이번 태스크에서 하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: remove stale React workbench mode contract.
- [x] 입력: workbench options/callbacks.
- [x] 출력: no `viewMode`/`onMode` requirement at desktop React boundary.
- [x] 성공 조건: workbench source no longer references `DocumentEditorViewMode` or `renderPreviewBlock`.
- [x] 실패 조건: unused mode state remains and hides future regressions.

### Functional Unit 2

- [x] 구현할 기능: remove stale desktop entry mode state.
- [x] 입력: desktop entry composition.
- [x] 출력: no `editorViewMode` state or `setEditorViewMode` callback wiring.
- [x] 성공 조건: authoring composition only passes plainTextEditorOpen and source callbacks.
- [x] 실패 조건: hidden mode state continues to exist without UI.

### Functional Unit 3

- [x] 구현할 기능: update action manifests and smoke required actions.
- [x] 입력: manifest/static smoke action lists.
- [x] 출력: no required `authoring-mode-*` actions.
- [x] 성공 조건: packaged smoke does not require removed UI controls.
- [x] 실패 조건: smoke/manifest demands UI controls that no longer exist.

## 5. Architecture Notes

- [x] 변경되는 계층은 desktop adapter/UI composition과 test/static manifest다.
- [x] domain, usecase, Rust/Tauri 저장/이력/projection 경로는 변경하지 않는다.
- [x] `packages/ui` legacy model은 후속 compatibility cleanup으로 남긴다.
- [x] React WYSIWYG surface는 save, Tauri invoke, projection refresh를 직접 호출하지 않는다.
- [x] CodeMirror source editor는 plain text modal boundary에만 남긴다.
- [x] 외부 시스템 접근, 파일시스템 접근, 환경 변수 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] mode persistence를 localStorage/sessionStorage에 추가하지 않는다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] clean install 기본 UX는 WYSIWYG default로 유지한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] UI cleanup을 운영 로그로 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] removed action 목록을 운영 로그로 남기지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] static/source tests와 baseline tests로 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크는 save/restore/attachment state machine을 변경하지 않는다.
- [x] stale `source/split/preview` mode state를 제거한다.
- [x] 새로운 boolean flag 조합을 추가하지 않는다.
- [x] plain text modal open/close state는 기존 명시 state로 유지한다.
- [x] body 변경은 `onBodyChange` 하나로 귀결한다.
- [x] 상태 변경은 기존 테스트로 검증한다.

## 9. TDD Plan

- [x] 실패하는 static source test를 먼저 작성하거나 기존 source assertions를 강화한다.
- [x] 정상 케이스: `react_document_authoring_workbench.ts`에 `DocumentEditorViewMode`, `renderPreviewBlock`, `createMarkdownPreviewModel`이 없다.
- [x] 정상 케이스: `desktop_entry.ts`에 `editorViewMode`와 `setEditorViewMode`가 없다.
- [x] 정상 케이스: manifest/smoke source에 `authoring-mode-source/split/preview`가 없다.
- [x] 실패 케이스: removed action이 다시 추가되면 테스트가 실패한다.
- [x] 외부 의존성은 사용하지 않는다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 정리만 수행한다.
- [x] 정리 후 전체 관련 테스트를 실행한다.

## 10. Implementation Checklist

- [x] static source test를 먼저 추가하거나 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] React workbench unused imports, props, callbacks, helper를 제거한다.
- [x] desktop entry unused import/state/wiring을 제거한다.
- [x] action manifest와 packaged smoke required action list를 갱신한다.
- [x] query benchmark/test helper의 extra callback은 필요한 경우 정리한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 로그가 추가되지 않았는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.
- [x] task completion report를 업데이트한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 추가되지 않았다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합으로 추가되지 않았다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] 수행한 변경 사항을 요약한다.
  - desktop React workbench에서 `viewMode`, `onMode`, `DocumentEditorViewMode`, `createMarkdownPreviewModel`, `renderPreviewBlock` 계약을 제거했다.
  - desktop entry에서 `editorViewMode` state와 `setEditorViewMode` wiring을 제거했다.
  - action manifest, dynamic action family, packaged smoke required actions에서 `authoring-mode-source/split/preview`를 제거했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `apps/desktop/src/desktop_entry.ts`
  - `apps/desktop/src/core_ui_action_manifest.ts`
  - `apps/desktop/src/current_dynamic_ui_action_families.ts`
  - `apps/desktop/src/packaged_ui_smoke.ts`
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `.tasks/task013.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 45 pass.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 133 pass.
- [x] 검증한 항목을 기록한다.
  - desktop workbench/entry/smoke/manifest source에 removed mode action과 state가 남아 있지 않다.
  - plain text modal source entry와 WYSIWYG default는 유지된다.
  - 도메인, 유스케이스, Rust/Tauri, 설정, 로그 변경이 없다.
- [x] 남은 위험 요소를 기록한다.
  - `packages/ui`에는 standalone legacy `DocumentEditorViewMode` model과 tests가 남아 있다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - `packages/ui`의 legacy authoring preview/mode model을 WYSIWYG/PlainText 중심 모델로 전환해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [ ] 다음 태스크를 `taskXXX.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
