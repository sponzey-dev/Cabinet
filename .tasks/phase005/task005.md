# Task 005. Plain Text Editor Modal Shell

## 1. Task Purpose

- [x] 이 태스크의 목적은 `원문 편집` action을 실제 plain text editor modal shell에 연결하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 4. Plain Text Editor Window 목표에 기여한다.
- [x] 이 태스크 완료 후 사용자는 기본 WYSIWYG surface를 유지한 채 `원문 편집` 버튼으로 별도 원문 편집 패널을 열 수 있고, 해당 패널은 기존 CodeMirror source edit 경로를 사용해야 한다.

## 2. Current Context

- [x] Task 002에서 `원문 편집` action contract를 추가했다.
- [x] Task 003에서 WYSIWYG block presentation model을 추가했다.
- [x] Task 004에서 React WYSIWYG surface가 실제 block을 렌더링하게 했다.
- [x] 현재 `원문 편집` 버튼은 optional callback만 있고 실제 modal/panel state에 연결되지 않았다.

## 3. Scope

### Included

- [x] React authoring workbench에 plain text editor modal render 계약을 추가한다.
- [x] `desktop_entry.ts`에서 `원문 편집` open/close state를 명시적으로 소유하고 callbacks로 전달한다.
- [x] modal 안의 CodeMirror source region이 기존 `callbacks.onBodyChange`를 그대로 사용하도록 연결한다.

### Excluded

- [x] 기본 화면의 legacy source/split/preview control 제거는 이번 태스크에서 하지 않는다.
- [x] WYSIWYG inline edit는 구현하지 않는다.
- [x] 별도 OS native window 생성은 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: plain text modal render.
- [x] 입력: `plainTextEditorOpen`, `snapshot.body`.
- [x] 출력: `role="dialog"`, `data-editor-surface="plain-text"`, CodeMirror source host.
- [x] 성공 조건: modal이 열렸을 때 source editor host와 닫기 버튼이 보인다.
- [x] 실패 조건: modal이 body copy를 따로 소유한다.

### Functional Unit 2

- [x] 구현할 기능: open/close callback wiring.
- [x] 입력: `원문 편집` button click, close button click.
- [x] 출력: parent-owned explicit open/close state transition.
- [x] 성공 조건: button은 disabled가 아니고 callback boundary를 통해 상태를 바꿀 수 있다.
- [x] 실패 조건: DOM 직접 조작, localStorage, global mutable state를 사용한다.

### Functional Unit 3

- [x] 구현할 기능: source sync preservation.
- [x] 입력: modal CodeMirror `onChange` body.
- [x] 출력: 기존 `callbacks.onBodyChange` 호출.
- [x] 성공 조건: 저장/자동저장 경로를 우회하지 않는다.
- [x] 실패 조건: modal이 별도 save command 또는 Tauri command를 직접 호출한다.

## 5. Architecture Notes

- [x] 변경되는 계층은 React UI boundary, desktop entry composition, UI tests다.
- [x] 도메인, 유스케이스, 인프라, Rust/Tauri command는 변경하지 않는다.
- [x] open/close state는 React state로 소유하고 authoring controller는 modal 존재를 알지 못한다.
- [x] modal의 source editor는 기존 `CodeMirrorSourceRegion`을 재사용한다.
- [x] 외부 시스템 접근은 추가하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] modal open state는 props/state로만 전달한다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] localStorage/sessionStorage를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 문서 본문이나 modal state dump를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 고객 환경 기본 로그에 편집 원문을 기록하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 open/close/render 계약을 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크의 modal state는 `Closed`와 `Open`의 명시적 UI state로 제한한다.
- [x] 복잡한 editor session conflict state는 후속 태스크에서 정의한다.
- [x] boolean flag 조합을 여러 개 추가하지 않는다.
- [x] close는 body 저장을 직접 수행하지 않는다.
- [x] body dirty 여부는 기존 authoring controller save state를 따른다.
- [x] 상태 전이는 React callback boundary 테스트로 검증한다.

## 9. TDD Plan

- [x] 실패하는 React authoring render/callback test를 먼저 작성한다.
- [x] 정상 케이스: `원문 편집` button이 callback이 있을 때 enabled이고 click을 dispatch한다.
- [x] 정상 케이스: `plainTextEditorOpen` true면 dialog와 CodeMirror source host가 렌더링된다.
- [x] 실패 케이스: modal이 문서 본문을 로그 또는 data attribute에 노출하지 않는다.
- [x] 경계값: modal closed면 dialog가 렌더링되지 않는다.
- [x] 외부 의존성은 React function render helper와 fake callbacks로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 상태 전이는 open/close callback 호출로 검증한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 중복 modal markup helper만 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] workbench callback/options/props에 plain text open/close 계약을 추가한다.
- [x] plain text modal render helper를 추가한다.
- [x] `desktop_entry.ts`에서 modal open state를 소유하고 callbacks를 연결한다.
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
  - `원문 편집` action을 parent-owned open/close state에 연결했다.
  - plain text editor modal을 shell global layer에 추가하고 기존 `CodeMirrorSourceRegion`을 재사용했다.
  - modal source editor가 기존 `onBodyChange` callback을 사용해 authoring controller dirty/autosave/save 경로를 우회하지 않게 했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `apps/desktop/src/desktop_entry.ts`
  - `.tasks/task005.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 37 pass, 0 fail.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 118 pass, 0 fail.
- [x] 검증한 항목을 기록한다.
  - plain text modal은 body를 별도 data attribute로 소유하지 않는다.
  - 새 설정, 로그, 외부 I/O, domain/usecase/Tauri command 변경을 추가하지 않았다.
  - 기존 CodeMirror source region, markdown preview, packaged smoke 계약이 유지된다.
- [x] 남은 위험 요소를 기록한다.
  - WYSIWYG block 자체는 아직 직접 수정할 수 없다.
  - modal focus trap과 keyboard escape 정책은 후속 UI polish에서 강화해야 한다.
  - 기본 화면 legacy source/split/preview control은 아직 남아 있다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 WYSIWYG block edit event를 `applyWysiwygMarkdownBlockTextEdit`와 `onBodyChange`에 연결해야 한다.
  - stale range 발생 시 원문 편집 modal을 열 수 있는 사용자-facing fallback을 제공해야 한다.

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
