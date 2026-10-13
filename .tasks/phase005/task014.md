# Task 014. Shared UI Authoring Model WYSIWYG Contract

## 1. Task Purpose

- [x] 이 태스크의 목적은 `packages/ui`의 document authoring workspace model을 legacy `source/split/preview` mode 계약에서 WYSIWYG default와 plain text modal source entry 계약으로 전환하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 1의 editor mode contract 정리와 Phase 4의 plain text editor 분리 목표에 기여한다.
- [x] 이 태스크 완료 후 shared UI authoring model은 `viewMode`와 `availableModes`를 제공하지 않고, WYSIWYG surface와 plain text source entry capability를 명시해야 한다.

## 2. Current Context

- [x] Task 013에서 desktop app boundary의 legacy mode state와 action manifest를 제거했다.
- [x] `packages/ui/src/index.ts`에는 여전히 `DocumentEditorViewMode`, `DocumentEditorViewModeEvent`, `transitionDocumentEditorViewMode`가 남아 있음을 확인했다.
- [x] `createDocumentAuthoringWorkspaceModel`은 `viewMode: "split"`과 `availableModes: ["source", "preview", "split"]`를 반환함을 확인했다.
- [x] desktop smoke tests는 shared model의 `viewMode`를 아직 검증함을 확인했다.

## 3. Scope

### Included

- [x] `packages/ui` authoring workspace model에서 `viewMode`와 `availableModes`를 제거한다.
- [x] authoring workspace model에 `editorSurface: "wysiwyg"`와 `sourceEntry: "plain-text-modal"`을 추가한다.
- [x] UI package tests와 desktop smoke tests를 새 계약으로 갱신한다.

### Excluded

- [x] Markdown reading preview model 제거는 이번 태스크에서 하지 않는다.
- [x] restore preview, diff preview, markdown preview parser는 이번 태스크에서 변경하지 않는다.
- [x] React WYSIWYG renderer 기능 변경은 이번 태스크에서 하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: authoring workspace model contract update.
- [x] 입력: current document and history page.
- [x] 출력: `editorSurface: "wysiwyg"`, `sourceEntry: "plain-text-modal"`.
- [x] 성공 조건: model JSON에 `viewMode`, `availableModes`, `source`, `split`, `preview` mode list가 없다.
- [x] 실패 조건: shared model이 legacy modes를 계속 권장한다.

### Functional Unit 2

- [x] 구현할 기능: remove legacy mode transition API from UI package.
- [x] 입력: UI source exports.
- [x] 출력: no `DocumentEditorViewModeEvent` or `transitionDocumentEditorViewMode`.
- [x] 성공 조건: tests no longer import mode transition API.
- [x] 실패 조건: downstream code can still model the removed desktop mode controls as active authoring modes.

### Functional Unit 3

- [x] 구현할 기능: update desktop smoke wrapper expectations.
- [x] 입력: `createDesktopDocumentAuthoringWorkspace` wrapper.
- [x] 출력: wrapper exposes the new shared authoring model fields.
- [x] 성공 조건: desktop smoke validates WYSIWYG source entry contract and current/history separation.
- [x] 실패 조건: desktop smoke still expects split source/preview mode.

## 5. Architecture Notes

- [x] 변경되는 계층은 shared UI presentation model과 tests다.
- [x] domain, usecase, Rust/Tauri 저장/이력/projection 경로는 변경하지 않는다.
- [x] Markdown reading preview remains available for reading/diff/restore contexts.
- [x] authoring model must not import React, CodeMirror, Tauri, DOM, filesystem, or environment.
- [x] source entry is a capability descriptor, not an implementation detail.
- [x] 외부 시스템 접근, 파일시스템 접근, 환경 변수 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] WYSIWYG default는 shared model constant로 고정한다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] mode persistence를 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] model cleanup을 운영 로그로 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] removed mode state를 운영 로그로 남기지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] package tests와 desktop smoke tests로 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크는 save/restore/attachment state machine을 변경하지 않는다.
- [x] legacy `source/split/preview` mode transition state를 제거한다.
- [x] 새로운 boolean flag 조합을 추가하지 않는다.
- [x] source entry는 `plain-text-modal` value로 명시한다.
- [x] body 변경은 기존 authoring controller path에서만 다룬다.
- [x] 상태 변경은 package tests로 검증한다.

## 9. TDD Plan

- [x] 실패하는 package UI tests를 먼저 수정한다.
- [x] 정상 케이스: authoring workspace model은 `editorSurface: "wysiwyg"`를 가진다.
- [x] 정상 케이스: authoring workspace model은 `sourceEntry: "plain-text-modal"`을 가진다.
- [x] 실패 케이스: `viewMode` 또는 `availableModes`가 model에 남아 있으면 테스트가 실패한다.
- [x] 정상 케이스: desktop authoring smoke validates new shared model fields.
- [x] 실패 케이스: UI source에 `transitionDocumentEditorViewMode`가 남아 있으면 테스트가 실패한다.
- [x] 외부 의존성은 사용하지 않는다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 정리만 수행한다.
- [x] 정리 후 전체 관련 테스트를 실행한다.

## 10. Implementation Checklist

- [x] package UI tests를 먼저 수정한다.
- [x] desktop smoke test를 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `DocumentEditorViewMode` type/event/transition을 제거한다.
- [x] `DocumentAuthoringWorkspaceModel` fields를 갱신한다.
- [x] `createDocumentAuthoringWorkspaceModel` output을 갱신한다.
- [x] stale imports를 제거한다.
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

- [x] 수행한 변경 사항을 요약한다.
  - `packages/ui`의 authoring workspace model에서 legacy `viewMode`, `availableModes`, mode event/transition API를 제거했다.
  - authoring model은 `editorSurface: "wysiwyg"`와 `sourceEntry: "plain-text-modal"`만 노출한다.
  - Markdown reading preview model과 document editor save state machine은 그대로 유지했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `packages/ui/src/index.ts`
  - `packages/ui/tests/document_authoring_preview_model_tests.ts`
  - `apps/desktop/tests/desktop_document_authoring_smoke_tests.ts`
  - `.tasks/task014.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types packages/ui/tests/document_authoring_preview_model_tests.ts apps/desktop/tests/desktop_document_authoring_smoke_tests.ts` -> 6 pass.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts apps/desktop/tests/desktop_document_authoring_smoke_tests.ts` -> 134 pass.
- [x] 검증한 항목을 기록한다.
  - shared authoring model no longer exports legacy mode transition API.
  - desktop wrapper exposes the new WYSIWYG/plain text source entry contract.
  - no filesystem, network, environment, or logging dependency was introduced.
- [x] 남은 위험 요소를 기록한다.
  - 일부 React authoring test names still mention split/source/preview although assertions target WYSIWYG behavior; follow-up cleanup can rename tests without behavior change.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 user-visible WYSIWYG shell consistency and plain text entry affordance를 중심으로 남은 UI polish 또는 missing source-modal integration gaps를 검증해야 한다.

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
