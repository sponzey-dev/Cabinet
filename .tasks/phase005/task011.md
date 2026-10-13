# Task 011. WYSIWYG Code and Quote Block Presentation

## 1. Task Purpose

- [x] 이 태스크의 목적은 WYSIWYG surface에서 fenced code block과 blockquote/callout 계열을 raw Markdown 문법 없이 표시하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 2와 Phase 3의 code block, blockquote/callout 1차 지원 목표에 기여한다.
- [x] 이 태스크 완료 후 사용자는 기본 문서 화면에서 ````` fence, `>` prefix, callout marker를 직접 보지 않고 읽기 좋은 block으로 확인하며, 필요한 경우 원문 편집으로 이동할 수 있어야 한다.

## 2. Current Context

- [x] Task 010까지 heading, paragraph, checklist, table, fallback, inline references의 WYSIWYG 표시 계약이 구현되었다.
- [x] 현재 fenced code block과 blockquote는 paragraph로 취급되어 raw Markdown marker가 WYSIWYG 화면에 노출될 수 있다.
- [x] code/quote block을 contentEditable로 직접 편집하면 indentation, fence, quote prefix를 손상할 수 있으므로 이번 태스크는 presentation과 plain text fallback action에 한정한다.
- [x] 저장 데이터의 canonical form은 Markdown source string으로 유지되어야 한다.

## 3. Scope

### Included

- [x] `packages/editor` WYSIWYG presentation model에 `code_block`과 `blockquote` block type을 추가한다.
- [x] fenced code block의 language와 code content를 sourceRange와 함께 파싱한다.
- [x] blockquote/callout line의 `>` prefix와 callout marker를 숨기고 React WYSIWYG block으로 표시한다.

### Excluded

- [x] syntax highlighting engine 도입은 이번 태스크에서 하지 않는다.
- [x] code block inline editing, copy button, language selector는 이번 태스크에서 하지 않는다.
- [x] callout 종류별 색상/아이콘 디자인 확정은 이번 태스크에서 하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: fenced code block parser.
- [x] 입력: Markdown source with triple backtick fence.
- [x] 출력: `code_block` block with language, displayText, sourceRange.
- [x] 성공 조건: fence marker는 displayText에 포함되지 않는다.
- [x] 실패 조건: unclosed fence가 parser throw를 일으키거나 sourceRange를 잃는다.

### Functional Unit 2

- [x] 구현할 기능: blockquote/callout parser.
- [x] 입력: consecutive `>` prefixed lines.
- [x] 출력: `blockquote` block with optional calloutKind and displayText.
- [x] 성공 조건: `>` prefix와 `[!NOTE]` 같은 marker는 기본 display text에서 숨겨진다.
- [x] 실패 조건: raw marker가 사용자-facing paragraph text로 노출된다.

### Functional Unit 3

- [x] 구현할 기능: React readonly presentation and plain text action.
- [x] 입력: `code_block` 또는 `blockquote`.
- [x] 출력: readable block markup and `원문에서 편집` action.
- [x] 성공 조건: body/save/Tauri/projection을 직접 호출하지 않고 plain text editor callback만 호출한다.
- [x] 실패 조건: raw code fence 또는 quote prefix가 WYSIWYG visible markup에 노출된다.

## 5. Architecture Notes

- [x] 변경되는 계층은 `packages/editor` presentation model과 React UI boundary다.
- [x] domain, usecase, Rust/Tauri 저장/이력/projection 경로는 변경하지 않는다.
- [x] parser는 React, DOM, CodeMirror runtime에 의존하지 않는다.
- [x] React block은 save, Tauri invoke, projection refresh를 직접 호출하지 않는다.
- [x] 외부 시스템 접근, 파일시스템 접근, 환경 변수 접근을 추가하지 않는다.
- [x] code/quote sourceRange는 후속 source focus와 inline editing adapter에서 사용할 수 있도록 absolute source offset으로 유지한다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] code/quote presentation은 기본 WYSIWYG 계약으로 제공한다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] syntax highlighting 설정을 외부 파일로 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] code content, quote content, 문서 본문을 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] parser 결과를 운영 로그로 남기지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 parser와 UI를 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크는 editor session 상태머신을 변경하지 않는다.
- [x] code/quote block은 직접 editing state에 들어가지 않고 plain text edit action으로 이동한다.
- [x] 복잡한 boolean flag 조합을 추가하지 않는다.
- [x] 실패 상태는 unclosed code fence의 readonly presentation으로 표현한다.
- [x] body 변경은 수행하지 않는다.
- [x] 상태 전이는 callback 호출 테스트로 검증한다.

## 9. TDD Plan

- [x] 실패하는 editor parser test를 먼저 작성한다.
- [x] 정상 케이스: closed fenced code block은 language와 code text를 가진다.
- [x] 경계값: unclosed fenced code block은 EOF까지 code block으로 파싱되고 throw하지 않는다.
- [x] 정상 케이스: blockquote는 `>` prefix 없이 displayText를 가진다.
- [x] 정상 케이스: callout marker는 calloutKind로 분리되고 displayText에서 숨겨진다.
- [x] 실패하는 React render test를 먼저 작성한다.
- [x] React test는 raw fence, quote prefix, callout marker가 visible WYSIWYG surface에 노출되지 않는지 검증한다.
- [x] 외부 의존성은 fake callbacks로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 중복 helper를 정리한다.

## 10. Implementation Checklist

- [x] editor parser 테스트를 먼저 수정한다.
- [x] React UI 테스트를 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `code_block`과 `blockquote` block type을 추가한다.
- [x] code fence parser를 추가한다.
- [x] blockquote/callout parser를 추가한다.
- [x] React readonly block renderer를 추가한다.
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
  - WYSIWYG presentation model에 `code_block`과 `blockquote` block type을 추가했다.
  - fenced code block은 language, displayText, sourceRange를 제공하며 closed/unclosed fence 모두 throw 없이 파싱한다.
  - blockquote/callout은 `>` prefix와 `[!NOTE]` marker를 displayText에서 숨기고 calloutKind를 분리한다.
  - React WYSIWYG surface에 readonly code/quote renderer와 plain text edit action을 추가했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `packages/editor/src/index.ts`
  - `packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `.tasks/task011.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types packages/editor/tests/wysiwyg_markdown_presentation_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 54 pass.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 131 pass.
- [x] 검증한 항목을 기록한다.
  - code fence, quote prefix, callout marker가 WYSIWYG visible surface에 노출되지 않는다.
  - code/quote action은 `onOpenPlainTextEditor` callback만 호출한다.
  - 도메인, 유스케이스, Rust/Tauri, 설정, 로그 변경이 없다.
- [x] 남은 위험 요소를 기록한다.
  - syntax highlighting, copy button, language selector, direct code/quote editing은 아직 구현되지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Phase 4/5의 plain text sync와 autosave/projection lifecycle 검증을 강화해야 한다.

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
