# Task 012. WYSIWYG Default Surface and Plain Text Only Source Entry

## 1. Task Purpose

- [x] 이 태스크의 목적은 기본 문서 본문 영역을 WYSIWYG surface로 고정하고 legacy source/split/preview mode 버튼과 기본 CodeMirror/preview 노출을 제거하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 1, Phase 3, Phase 4의 `wysiwyg_default + plain_text_window` 구조 목표에 기여한다.
- [x] 이 태스크 완료 후 사용자는 일반 문서 화면에서 Markdown 원문 editor를 바로 보지 않고, `원문 편집` modal을 열 때만 CodeMirror source editor를 사용해야 한다.

## 2. Current Context

- [x] Task 011까지 WYSIWYG parser와 React block renderer가 heading, paragraph, checklist, table, inline references, code, quote, fallback을 표시한다.
- [x] 현재 `react_document_authoring_workbench.ts`는 기본 옵션을 `viewMode: "split"`으로 두고, WYSIWYG, CodeMirror source, Markdown preview를 동시에 렌더링할 수 있다.
- [x] 현재 toolbar에는 legacy `원문`, `나란히`, `미리보기` mode buttons가 남아 있다.
- [x] `.tasks/plan.md`의 목표는 원문 편집을 별도 editor 창/modal로 분리하는 것이다.

## 3. Scope

### Included

- [x] 기본 authoring workspace에서 legacy `source/split/preview` mode buttons를 제거한다.
- [x] 기본 authoring workspace에서 CodeMirror source editor와 Markdown preview panel을 렌더링하지 않는다.
- [x] plain text modal이 열렸을 때만 CodeMirror source editor가 렌더링되며 `onBodyChange`로 동일 body sync를 유지한다.

### Excluded

- [x] CodeMirror runtime adapter 제거는 이번 태스크에서 하지 않는다.
- [x] `DocumentEditorViewMode` 타입 제거는 이번 태스크에서 하지 않는다.
- [x] packaged smoke의 실제 WebView visual capture 갱신은 후속 태스크에서 다룬다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: default WYSIWYG-only authoring workspace.
- [x] 입력: authoring snapshot and callbacks.
- [x] 출력: WYSIWYG surface only in the primary workspace.
- [x] 성공 조건: primary workspace에 `data-codemirror-host`와 `aria-label="Markdown 미리보기"`가 없다.
- [x] 실패 조건: 기본 문서 화면에서 source/split/preview panel이 함께 표시된다.

### Functional Unit 2

- [x] 구현할 기능: remove legacy mode controls from primary toolbar.
- [x] 입력: toolbar render.
- [x] 출력: `원문 편집` action only for source access.
- [x] 성공 조건: `authoring-mode-source`, `authoring-mode-split`, `authoring-mode-preview` action이 나오지 않는다.
- [x] 실패 조건: mode buttons가 남아 사용자 흐름이 흔들린다.

### Functional Unit 3

- [x] 구현할 기능: plain text modal source sync remains canonical.
- [x] 입력: plainTextEditorOpen true and CodeMirrorSourceRegion onChange.
- [x] 출력: `callbacks.onBodyChange(nextBody)` 호출.
- [x] 성공 조건: modal source editor가 별도 body owner를 만들지 않는다.
- [x] 실패 조건: modal source editor가 local state 또는 separate body prop을 가진다.

## 5. Architecture Notes

- [x] 변경되는 계층은 React UI boundary와 UI tests다.
- [x] domain, usecase, Rust/Tauri 저장/이력/projection 경로는 변경하지 않는다.
- [x] authoring controller는 editor mode를 알지 못한다.
- [x] React WYSIWYG surface는 save, Tauri invoke, projection refresh를 직접 호출하지 않는다.
- [x] CodeMirror source editor는 plain text modal boundary에만 남긴다.
- [x] 외부 시스템 접근, 파일시스템 접근, 환경 변수 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] WYSIWYG default는 local UI contract로 고정한다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] localStorage/sessionStorage로 mode persistence를 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 문서 본문이나 editor mode state를 운영 로그에 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] legacy mode 제거를 로그로 대체하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] UI tests로 render contract를 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크는 authoring save state machine을 변경하지 않는다.
- [x] plain text modal open/close는 existing boolean state를 유지하되 primary mode boolean 조합을 추가하지 않는다.
- [x] source/split/preview mode 전이는 기본 UI에서 제거한다.
- [x] 복잡한 boolean flag 조합을 추가하지 않는다.
- [x] body 변경은 `onBodyChange` 하나로 귀결한다.
- [x] modal source sync는 callback 호출 테스트로 검증한다.

## 9. TDD Plan

- [x] 실패하는 React render test를 먼저 작성하거나 기존 mode 기대 테스트를 WYSIWYG default 기대조건으로 수정한다.
- [x] 정상 케이스: 기본 render에서 WYSIWYG surface만 primary workspace에 존재한다.
- [x] 정상 케이스: legacy mode button action이 markup에 없다.
- [x] 정상 케이스: plain text modal이 열렸을 때 CodeMirror source host가 존재한다.
- [x] 정상 케이스: modal CodeMirrorSourceRegion `onChange`는 `onBodyChange`를 호출한다.
- [x] 실패 케이스: 기본 render에서 Markdown source/preview가 노출되면 테스트가 실패한다.
- [x] 외부 의존성은 fake callbacks로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 중복 helper를 정리한다.

## 10. Implementation Checklist

- [x] React UI 테스트를 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] default `viewMode` dependency를 primary render에서 제거한다.
- [x] legacy mode buttons를 primary toolbar에서 제거한다.
- [x] primary workspace CodeMirrorSourceRegion과 Markdown preview 렌더 조건을 제거한다.
- [x] plain text modal CodeMirror source sync를 유지한다.
- [x] raw source 노출이 없는지 확인한다.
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
  - 기본 authoring workspace를 WYSIWYG-only surface로 고정했다.
  - legacy `authoring-mode-source/split/preview` buttons를 toolbar에서 제거했다.
  - primary CodeMirror source editor와 Markdown preview panel을 제거하고, CodeMirror는 plain text modal에만 남겼다.
  - plain text modal의 source change가 `callbacks.onBodyChange(nextBody)`로 전달되는 계약 테스트를 추가했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `.tasks/task012.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 44 pass.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 132 pass.
- [x] 검증한 항목을 기록한다.
  - 기본 render에 legacy mode action, primary CodeMirror host, Markdown preview panel이 없다.
  - plain text modal이 열렸을 때만 CodeMirror source host가 렌더링된다.
  - modal source editor는 separate body owner 없이 canonical body callback을 호출한다.
- [x] 남은 위험 요소를 기록한다.
  - `DocumentEditorViewMode` 타입과 `packages/ui`의 legacy source/split/preview state machine 테스트는 아직 후속 정리 대상이다.
  - 실제 WebView visual capture 기반 smoke 갱신은 아직 수행하지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - stale `viewMode` prop 사용처와 legacy editor state tests를 Tidy First로 정리해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [x] 다음 태스크를 `taskXXX.md`로 생성한다.
- [x] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
