# Task 002. WYSIWYG Surface Placeholder and Plain Text Action Contract

## 1. Task Purpose

- [x] 이 태스크의 목적은 기본 문서 화면에 WYSIWYG surface 계약을 추가하고 `원문 편집` action을 명시적으로 노출하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 1. Editor Mode Contract 정리 목표에 기여한다.
- [x] 이 태스크 완료 후 기본 문서 화면은 WYSIWYG 전환을 위한 stable region/action contract를 갖고, 기존 source editor fallback은 깨지지 않아야 한다.

## 2. Current Context

- [x] Task 001에서 `DocumentEditorViewMode`, `CodeMirrorSourceRegion`, CodeMirror replacement helper, source/split/preview selector 의존성을 확인했다.
- [x] 현재 기본 editor mode는 `desktop_entry.ts`의 `"split"`이다.
- [x] 현재 `react_document_authoring_workbench.ts`는 `source`, `split`, `preview` mode control을 렌더링한다.
- [x] packaged smoke는 현재 기본 화면의 `[data-codemirror-host="mounted"]`를 직접 찾는다.
- [x] 이번 태스크는 plain text dialog를 만들지 않고, 다음 태스크에서 dialog를 구현할 수 있는 UI 계약만 만든다.

## 3. Scope

### Included

- [x] 기본 문서 화면에 WYSIWYG surface placeholder region을 추가한다.
- [x] `원문 편집` action button을 추가한다.
- [x] 기존 source/split/preview fallback과 저장/자동저장 callback을 유지한다.

### Excluded

- [x] Markdown block parser를 구현하지 않는다.
- [x] Plain Text editor dialog를 구현하지 않는다.
- [x] CodeMirror source editor를 기본 화면에서 제거하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: WYSIWYG placeholder surface contract.
- [x] 입력: `DesktopDocumentAuthoringSnapshot.body`, existing preview model.
- [x] 출력: `data-editor-surface="wysiwyg"` 또는 동등한 stable selector를 가진 문서 region.
- [x] 성공 조건: 기본 authoring render에서 WYSIWYG region이 존재한다.
- [x] 실패 조건: source editor fallback이나 preview render가 사라진다.

### Functional Unit 2

- [x] 구현할 기능: Plain Text editor open action contract.
- [x] 입력: 사용자 click 가능한 `원문 편집` button.
- [x] 출력: 다음 태스크에서 dialog open state로 연결할 수 있는 callback/action selector.
- [x] 성공 조건: button label과 aria-label이 한국어로 일관되고 source body를 직접 저장하지 않는다.
- [x] 실패 조건: button이 save, projection, Tauri command를 직접 호출한다.

### Functional Unit 3

- [x] 구현할 기능: 기존 fallback 보존 검증.
- [x] 입력: 기존 source/split/preview tests.
- [x] 출력: 기존 baseline tests pass.
- [x] 성공 조건: 기존 baseline 중 관련 테스트가 계속 통과한다.
- [x] 실패 조건: 기존 packaged smoke source host contract가 깨진다.

## 5. Architecture Notes

- [x] 변경되는 계층은 React UI boundary와 UI tests다.
- [x] 도메인, 유스케이스, 인프라, Tauri transport는 변경하지 않는다.
- [x] WYSIWYG placeholder는 저장 command, projection command, graph query를 직접 호출하지 않는다.
- [x] Plain Text action은 callback/action contract만 만들고 외부 I/O를 수행하지 않는다.
- [x] 필요한 인터페이스는 React callback prop 수준으로 제한한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값은 읽지 않는다.
- [x] 외부 환경 값을 전역 상수처럼 사용하지 않는다.
- [x] editor feature flag를 런타임 중간에 삽입하지 않는다.
- [x] UI 기본값은 props/state default로만 표현한다.
- [x] localStorage/sessionStorage를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 문서 본문이나 UI state dump를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 활성화 조건이 필요한 debug facility를 만들지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 출력으로 UI 동작을 대체하지 않는다.

## 8. State Machine Requirements

- [x] 이번 태스크에서는 완전한 editor state machine을 구현하지 않는다.
- [x] WYSIWYG placeholder와 Plain Text action은 다음 태스크의 `PlainTextDialogState`로 연결될 수 있게 이름을 안정화한다.
- [x] boolean flag 조합을 새로 추가하지 않는다.
- [x] 실패 상태는 아직 UI dialog가 없으므로 구현하지 않는다.
- [x] 종료 상태는 기존 authoring lifecycle을 따른다.
- [x] 상태 전이 테스트는 다음 dialog 태스크에서 작성한다.

## 9. TDD Plan

- [x] 실패하는 React authoring test를 먼저 작성한다.
- [x] 테스트 대상은 `createDesktopDocumentAuthoringWorkbenchElement` render contract다.
- [x] 정상 케이스: WYSIWYG placeholder와 `원문 편집` action이 렌더링된다.
- [x] 실패 케이스: source editor fallback selector가 사라지지 않는다.
- [x] 경계값: preview-only mode에서도 raw source host가 렌더링되지 않는 기존 테스트를 유지한다.
- [x] 외부 의존성은 React server render와 existing fake callbacks로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 상태 전이 테스트는 작성하지 않는다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 중복 selector 또는 label만 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 로그가 추가되지 않았는지 확인한다.
- [x] 새 상태 플래그가 추가되지 않았는지 확인한다.
- [x] 관련 테스트를 실행한다.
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
- [x] 기능 변경과 정리 작업이 가능한 한 분리되었다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] 수행한 변경 사항을 요약한다.
  - 기본 문서 authoring 화면에 `data-editor-surface="wysiwyg"` placeholder surface를 추가했다.
  - `data-action="open-plain-text-editor"`와 `aria-label="Markdown 원문 편집"`을 가진 `원문 편집` action 계약을 추가했다.
  - 기존 CodeMirror source fallback, split preview, markdown preview, save/autosave callback 경로를 유지했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `.tasks/task002.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 35 pass, 0 fail.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 112 pass, 0 fail.
- [x] 검증한 항목을 기록한다.
  - React UI boundary에만 변경을 제한했다.
  - 새 환경 설정, 로그, 도메인/유스케이스 변경, Tauri transport 변경을 추가하지 않았다.
  - 기존 source/split/preview fallback과 packaged smoke 계약이 유지됨을 baseline으로 확인했다.
- [x] 남은 위험 요소를 기록한다.
  - WYSIWYG surface는 아직 placeholder이며 Markdown block parser, inline editing, plain text dialog state는 구현되지 않았다.
  - `원문 편집` action은 아직 optional callback 계약만 있고 실제 dialog open flow는 후속 태스크가 필요하다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 `.tasks/plan.md` Phase 2에 따라 Markdown source를 WYSIWYG block presentation model로 변환하는 parser/usecase-adjacent UI model 계약을 작성해야 한다.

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
