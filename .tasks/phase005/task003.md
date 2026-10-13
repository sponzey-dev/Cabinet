# Task 003. WYSIWYG Markdown Presentation Model Contract

## 1. Task Purpose

- [x] 이 태스크의 목적은 canonical Markdown source를 WYSIWYG surface가 사용할 수 있는 block presentation model로 변환하는 순수 editor 계약을 추가하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 2. WYSIWYG Markdown Presentation Model 목표에 기여한다.
- [x] 이 태스크 완료 후 React UI와 CodeMirror runtime 없이도 heading, paragraph, checklist, table block을 source range와 함께 파싱하고, stale range edit를 안정적인 error code로 거부할 수 있어야 한다.

## 2. Current Context

- [x] Task 001에서 현재 editor/source/smoke 의존성을 감사했다.
- [x] Task 002에서 기본 authoring UI에 WYSIWYG placeholder와 `원문 편집` action 계약을 추가했다.
- [x] 현재 `packages/editor`는 Markdown formatting command, wikilink decoration, asset reference decoration, collaboration adapter를 제공한다.
- [x] 현재 WYSIWYG block model, source range 기반 block edit command, stale range error result가 없다.
- [x] 이번 태스크는 UI 렌더링을 구현하지 않고 WYSIWYG surface가 사용할 순수 모델 계약만 만든다.

## 3. Scope

### Included

- [x] Markdown source를 WYSIWYG block model로 변환하는 `createWysiwygMarkdownPresentationModel` 계약을 추가한다.
- [x] heading, paragraph, checklist, table block의 source range와 display metadata를 파싱한다.
- [x] block text edit가 expected source range와 current body 조각을 검증한 뒤 `nextBody`를 반환하거나 stale error를 반환한다.

### Excluded

- [x] React WYSIWYG surface 렌더링은 구현하지 않는다.
- [x] CodeMirror decoration/widget/plugin은 구현하지 않는다.
- [x] wikilink, markdown link, asset reference inline mark 편집은 후속 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: Markdown source to WYSIWYG block parser.
- [x] 입력: Markdown body string.
- [x] 출력: `mode: "wysiwyg-markdown-presentation"`과 block list.
- [x] 성공 조건: heading, paragraph, checklist, table이 deterministic block model로 반환된다.
- [x] 실패 조건: parser가 DOM, React, CodeMirror runtime type에 의존한다.

### Functional Unit 2

- [x] 구현할 기능: source range와 editable/fallback metadata.
- [x] 입력: line-based Markdown body.
- [x] 출력: 각 block의 `blockId`, `blockType`, `sourceRange`, `displayText`, `editable`, optional metadata.
- [x] 성공 조건: table alignment row는 table metadata로 포함되고 별도 paragraph로 오인되지 않는다.
- [x] 실패 조건: 사용자-facing model에 내부 document/version/file path를 포함한다.

### Functional Unit 3

- [x] 구현할 기능: stale-safe block text edit.
- [x] 입력: current body, target source range, expected source text, replacement source text.
- [x] 출력: 성공 시 `status: "Applied"`와 `nextBody`, 실패 시 `status: "Rejected"`와 `errorCode`.
- [x] 성공 조건: range가 stale이면 body를 변경하지 않는다.
- [x] 실패 조건: stale range에서 다른 block을 덮어쓴다.

## 5. Architecture Notes

- [x] 변경되는 계층은 `packages/editor`와 해당 단위 테스트다.
- [x] 도메인, 유스케이스, 인프라, React UI, Tauri transport는 변경하지 않는다.
- [x] parser와 edit command는 외부 I/O를 수행하지 않는 pure function으로 작성한다.
- [x] `packages/editor` public model은 React element, DOM node, CodeMirror runtime type을 포함하지 않는다.
- [x] source range는 UTF-16 string offset 기준으로 정의하고 기존 `EditorSourceRange` 타입을 재사용한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값은 프로그램 시작 시에도 이번 태스크에서 읽지 않는다.
- [x] parser feature set은 runtime feature flag로 제어하지 않는다.
- [x] 환경 값은 전역 상수처럼 사용하지 않는다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] localStorage/sessionStorage를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 문서 본문, block text, source range 원문을 운영 로그에 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] parser failure detail을 고객 환경 기본 로그에 노출하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 parser 결과를 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크에는 장기 editor session 상태머신을 구현하지 않는다.
- [x] block edit command는 `Applied`와 `Rejected` result union으로 명시적 종료 상태를 표현한다.
- [x] stale range, invalid range는 안정적인 error code로 표현한다.
- [x] 복잡한 boolean flag 조합을 추가하지 않는다.
- [x] 상태 전이는 후속 plain text/WYSIWYG 동시 편집 정책 태스크에서 정의한다.
- [x] 이번 태스크의 result union은 후속 상태머신에서 사용할 수 있게 결정적으로 유지한다.

## 9. TDD Plan

- [x] 실패하는 `packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`를 먼저 작성한다.
- [x] 정상 케이스: heading, paragraph, checklist, table을 source range와 함께 파싱한다.
- [x] 정상 케이스: table alignment row를 `alignments` metadata로 파싱한다.
- [x] 실패 케이스: stale source range edit가 `WYSIWYG_MARKDOWN_STALE_RANGE`로 reject된다.
- [x] 경계값: 빈 body는 빈 block list를 반환한다.
- [x] 외부 의존성은 사용하지 않는다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 상태 전이가 있다면 result union 값으로 검증한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 중복 parser helper를 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `packages/editor/src/index.ts`에 타입과 pure functions를 추가한다.
- [x] heading, paragraph, checklist, table parser를 최소 구현한다.
- [x] stale-safe block edit function을 구현한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에 없는지 확인한다.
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
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 result union으로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] 수행한 변경 사항을 요약한다.
  - `packages/editor`에 WYSIWYG Markdown presentation model 타입과 parser를 추가했다.
  - heading, paragraph, checklist, table block을 deterministic `blockId`, `blockType`, `sourceRange`, `displayText`, metadata로 반환하게 했다.
  - range와 expected source text가 일치할 때만 block text edit를 적용하고 stale/invalid range는 stable error code로 reject하게 했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`
  - `packages/editor/src/index.ts`
  - `.tasks/task003.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`: 3 pass, 0 fail.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 115 pass, 0 fail.
- [x] 검증한 항목을 기록한다.
  - 새 parser는 React, DOM, CodeMirror runtime import 없이 동작한다.
  - 새 parser와 edit command는 외부 설정, 로그, 파일시스템, 네트워크 접근을 추가하지 않는다.
  - 기존 source editing, collaboration, desktop authoring, packaged smoke 계약이 유지된다.
- [x] 남은 위험 요소를 기록한다.
  - WYSIWYG surface는 아직 parser model을 렌더링하지 않는다.
  - wikilink, markdown link, asset reference inline mark는 아직 block model metadata에 포함되지 않는다.
  - code block, callout, blockquote fallback/edit 정책은 후속 태스크가 필요하다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 React authoring workbench의 WYSIWYG placeholder가 `createWysiwygMarkdownPresentationModel` 결과를 렌더링하도록 연결해야 한다.
  - UI edit event는 아직 구현하지 말고 먼저 block render와 fallback source editor 보존을 검증한다.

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
