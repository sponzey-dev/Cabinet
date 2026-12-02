# Task 004. React WYSIWYG Block Surface Rendering

## 1. Task Purpose

- [x] 이 태스크의 목적은 Task 003의 WYSIWYG Markdown presentation model을 기본 문서 화면의 WYSIWYG surface에 연결하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 3. WYSIWYG Surface Rendering 목표에 기여한다.
- [x] 이 태스크 완료 후 기본 문서 화면은 placeholder 대신 heading, paragraph, checklist, table block을 사용자 친화적인 구조로 보여주고 기존 plain text/source fallback을 유지해야 한다.

## 2. Current Context

- [x] Task 002에서 `data-editor-surface="wysiwyg"` placeholder와 `원문 편집` action이 추가되었다.
- [x] Task 003에서 `createWysiwygMarkdownPresentationModel`과 stale-safe block edit command가 `packages/editor`에 추가되었다.
- [x] 현재 React authoring workbench는 아직 placeholder text만 렌더링한다.
- [x] 현재 CodeMirror source host와 Markdown preview는 fallback으로 유지되어야 한다.

## 3. Scope

### Included

- [x] React authoring workbench가 `createWysiwygMarkdownPresentationModel`을 사용해 WYSIWYG block list를 렌더링한다.
- [x] heading, paragraph, checklist, table block을 stable selector와 한국어 접근성 기준에 맞게 표시한다.
- [x] 기존 source/split/preview fallback과 save/body change callback 계약을 유지한다.

### Excluded

- [x] inline block editing event는 구현하지 않는다.
- [x] plain text editor modal/window는 구현하지 않는다.
- [x] CodeMirror decoration/widget/plugin은 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: WYSIWYG block render.
- [x] 입력: `DesktopDocumentAuthoringSnapshot.body`.
- [x] 출력: `data-wysiwyg-block-type`을 가진 heading, paragraph, checklist, table UI.
- [x] 성공 조건: placeholder text 대신 실제 block content가 표시된다.
- [x] 실패 조건: Markdown source 원문 전체나 내부 ID가 사용자-facing UI에 노출된다.

### Functional Unit 2

- [x] 구현할 기능: fallback 보존.
- [x] 입력: 기존 `viewMode`와 callbacks.
- [x] 출력: 기존 CodeMirror source region, preview region, save/autosave callback이 유지된다.
- [x] 성공 조건: 기존 authoring and packaged smoke tests가 통과한다.
- [x] 실패 조건: source editor fallback 또는 preview-only mode가 깨진다.

### Functional Unit 3

- [x] 구현할 기능: accessibility-safe structure.
- [x] 입력: parsed block metadata.
- [x] 출력: list/table semantics and stable selectors.
- [x] 성공 조건: interactive control을 새로 만들지 않고, checklist는 읽기 전용 visual indicator로 표시된다.
- [x] 실패 조건: 체크리스트를 disabled checkbox input으로 만들어 action inventory가 오염된다.

## 5. Architecture Notes

- [x] 변경되는 계층은 React UI boundary와 UI tests다.
- [x] `packages/editor`의 pure parser를 소비하지만 React UI가 parser 로직을 재구현하지 않는다.
- [x] 도메인, 유스케이스, 인프라, Tauri transport는 변경하지 않는다.
- [x] WYSIWYG surface는 저장 command, projection command, graph query를 직접 호출하지 않는다.
- [x] external I/O를 추가하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값은 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] editor 기본 렌더는 props와 snapshot body만 사용한다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] localStorage/sessionStorage를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 문서 본문이나 block content를 운영 로그에 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] parser result 전체 dump를 남기지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 UI 구조를 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크에서는 editor session 상태머신을 구현하지 않는다.
- [x] WYSIWYG surface는 읽기/표시용 block rendering만 수행한다.
- [x] 새 boolean 조합 state를 추가하지 않는다.
- [x] edit/open/close state transition은 후속 plain text dialog 태스크에서 정의한다.
- [x] failure state는 parser가 throw하지 않는 현재 계약을 따른다.
- [x] 상태 전이 테스트는 후속 태스크에서 작성한다.

## 9. TDD Plan

- [x] 실패하는 React authoring render test를 먼저 작성한다.
- [x] 정상 케이스: WYSIWYG surface에 heading, paragraph, checklist, table block이 렌더링된다.
- [x] 실패 케이스: placeholder text가 계속 노출되지 않는다.
- [x] 경계값: source/split/preview fallback selector가 유지된다.
- [x] 외부 의존성은 React server render와 fake callbacks로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 상태 전이는 이번 태스크에서 추가하지 않는다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 중복 rendering helper만 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `react_document_authoring_workbench.ts`에서 editor parser를 import한다.
- [x] WYSIWYG block render helper를 추가한다.
- [x] heading, paragraph, checklist, table render를 구현한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 로그가 추가되지 않았는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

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
  - React authoring workbench가 `createWysiwygMarkdownPresentationModel` 결과를 사용해 WYSIWYG surface를 렌더링하도록 연결했다.
  - heading, paragraph, checklist, table block을 `data-wysiwyg-block-type` selector와 semantic HTML로 표시했다.
  - raw HTML source는 WYSIWYG에서 원문을 노출하지 않는 fallback block으로 처리해 기존 unsafe source 검증을 유지했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`
  - `packages/editor/src/index.ts`
  - `.tasks/task004.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`: 4 pass, 0 fail.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 36 pass, 0 fail.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 117 pass, 0 fail.
- [x] 검증한 항목을 기록한다.
  - 기존 CodeMirror source fallback과 Markdown preview fallback이 유지된다.
  - React UI boundary 외에 domain/usecase/Tauri transport를 변경하지 않았다.
  - 새 환경 설정, 로그, 외부 I/O를 추가하지 않았다.
- [x] 남은 위험 요소를 기록한다.
  - WYSIWYG block은 아직 직접 편집할 수 없다.
  - plain text editor는 아직 별도 dialog/window로 열리지 않는다.
  - wikilink, markdown link, asset reference inline 렌더 metadata는 후속 태스크가 필요하다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 `원문 편집` action을 실제 plain text editor modal state와 CodeMirror source host에 연결해야 한다.
  - plain text editor에서 body 변경 시 기존 `onBodyChange -> authoringController.changeContent` 경로가 유지되는지 테스트해야 한다.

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
