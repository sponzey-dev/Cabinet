# Task 010. WYSIWYG Inline Reference Presentation

## 1. Task Purpose

- [x] 이 태스크의 목적은 WYSIWYG surface에서 wikilink, Markdown link, asset reference를 raw Markdown 기호 없이 읽기 좋은 inline chip으로 표시하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 2의 inline mark parser와 Phase 3의 wikilink raw bracket 숨김 목표에 기여한다.
- [x] 이 태스크 완료 후 문단 안의 `[[문서|라벨]]`, `[라벨](URL)`, `![[asset:...|라벨]]`은 canonical body를 바꾸지 않고 사용자-facing UI에서 라벨 중심으로 표시되어야 한다.

## 2. Current Context

- [x] Task 009까지 heading, paragraph, checklist, table, fallback block의 WYSIWYG 기본 표시와 일부 edit bridge가 구현되었다.
- [x] `packages/editor`에는 `findWikilinkDecorations`와 `findAssetReferenceDecorations`가 있지만 WYSIWYG block model에는 inline token 계약이 없다.
- [x] 현재 paragraph WYSIWYG는 raw `[[...]]`와 `![[asset:...]]` 문자열을 그대로 표시한다.
- [x] inline reference 표시를 contentEditable block과 섞으면 blur 시 display text가 raw Markdown source를 덮어쓸 수 있으므로 이번 태스크는 presentation과 plain text fallback action에 한정한다.

## 3. Scope

### Included

- [x] `packages/editor` WYSIWYG presentation model에 inline node 타입을 추가한다.
- [x] paragraph와 heading block에 wikilink, Markdown link, asset reference inline node를 포함한다.
- [x] React WYSIWYG surface에서 inline reference를 chip/button 형태로 표시하고 raw Markdown bracket/source를 숨긴다.

### Excluded

- [x] inline reference target 변경, rename, autocomplete는 이번 태스크에서 하지 않는다.
- [x] inline reference click으로 실제 문서/첨부 이동을 실행하지 않는다.
- [x] CodeMirror decoration/plugin 구현은 이번 태스크에서 하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: WYSIWYG inline parser.
- [x] 입력: Markdown source string.
- [x] 출력: paragraph/heading block의 `inlines`.
- [x] 성공 조건: wikilink, Markdown link, asset reference가 label, target, sourceRange를 가진다.
- [x] 실패 조건: raw Markdown 기호를 display label로 사용하거나 source range가 본문과 맞지 않는다.

### Functional Unit 2

- [x] 구현할 기능: inline reference React rendering.
- [x] 입력: WYSIWYG inline nodes.
- [x] 출력: 사용자-facing chip/button markup.
- [x] 성공 조건: raw `[[`, `]]`, `![[asset:`, URL source가 기본 문단 표시에서 노출되지 않는다.
- [x] 실패 조건: 문서 ID, asset ID, 파일 경로, raw Markdown source가 visible text로 나온다.

### Functional Unit 3

- [x] 구현할 기능: inline reference block fallback edit action.
- [x] 입력: inline reference가 포함된 paragraph/heading block.
- [x] 출력: block-local `원문에서 편집` action.
- [x] 성공 조건: 직접 contentEditable edit 대신 plain text editor callback으로 연결한다.
- [x] 실패 조건: display label blur가 canonical Markdown source를 손상한다.

## 5. Architecture Notes

- [x] 변경되는 계층은 `packages/editor` presentation model과 React UI boundary다.
- [x] domain, usecase, Rust/Tauri 저장/이력/projection 경로는 변경하지 않는다.
- [x] inline parser는 React, DOM, CodeMirror runtime에 의존하지 않는다.
- [x] React WYSIWYG block은 save, Tauri invoke, projection refresh를 직접 호출하지 않는다.
- [x] 외부 시스템 접근, 파일시스템 접근, 환경 변수 접근을 추가하지 않는다.
- [x] inline sourceRange는 후속 CodeMirror decoration/focus adapter가 사용할 수 있도록 absolute source offset으로 유지한다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] inline reference presentation은 기본 WYSIWYG 계약으로 제공한다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] localStorage/sessionStorage를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 문서 본문, URL, asset ID, document target을 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] inline parser 결과를 운영 로그로 남기지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 inline parser와 UI를 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크는 editor session 상태머신을 변경하지 않는다.
- [x] inline reference가 있는 block은 직접 editing state에 들어가지 않고 plain text edit action으로 이동한다.
- [x] 복잡한 boolean flag 조합을 추가하지 않는다.
- [x] 실패 상태는 unsupported inline edit를 plain text action으로 표현한다.
- [x] body 변경은 수행하지 않는다.
- [x] 상태 전이는 callback 호출 테스트로 검증한다.

## 9. TDD Plan

- [x] 실패하는 editor parser test를 먼저 작성한다.
- [x] 정상 케이스: `[[Target|Target Label]]`이 wikilink inline node로 파싱된다.
- [x] 정상 케이스: `[External](https://example.com)`이 markdown link inline node로 파싱된다.
- [x] 정상 케이스: `![[asset:asset-private|Spec PDF]]`가 asset reference inline node로 파싱된다.
- [x] 실패 케이스: malformed inline source는 text node로 남는다.
- [x] 실패하는 React render test를 먼저 작성한다.
- [x] React test는 raw bracket, raw asset ID, raw URL이 visible paragraph text로 노출되지 않는지 검증한다.
- [x] 외부 의존성은 fake callbacks로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 중복 helper를 정리한다.

## 10. Implementation Checklist

- [x] editor parser 테스트를 먼저 수정한다.
- [x] React UI 테스트를 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] WYSIWYG inline node 타입과 parser를 추가한다.
- [x] heading/paragraph block에 inline node 배열을 추가한다.
- [x] React inline chip renderer를 추가한다.
- [x] inline reference가 있는 block은 contentEditable blur edit를 비활성화하고 plain text action을 제공한다.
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
  - WYSIWYG presentation model에 text, wikilink, markdown link, asset reference inline node를 추가했다.
  - heading/paragraph block이 absolute sourceRange를 가진 inline nodes를 제공한다.
  - React WYSIWYG surface가 inline reference를 chip으로 표시하고, raw bracket, raw URL, raw asset ID를 visible paragraph text에서 숨긴다.
  - inline reference가 포함된 block은 직접 contentEditable edit 대신 `원문에서 편집` action을 제공한다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `packages/editor/src/index.ts`
  - `packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `.tasks/task010.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types packages/editor/tests/wysiwyg_markdown_presentation_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 51 pass.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 128 pass.
- [x] 검증한 항목을 기록한다.
  - inline parser가 React, DOM, CodeMirror runtime에 의존하지 않는다.
  - 사용자-facing WYSIWYG paragraph에 raw `[[`, `![[asset:`, raw URL, raw asset ID가 노출되지 않는다.
  - body/save/Tauri/projection 경로를 직접 호출하지 않는다.
- [x] 남은 위험 요소를 기록한다.
  - inline reference target 변경, rename, autocomplete, 클릭 탐색은 아직 구현되지 않았다.
  - inline reference가 포함된 block은 직접 inline text edit가 아니라 plain text editor로 이동한다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - inline chip click/open callback 또는 source focus contract를 구현해야 한다.
  - link edit가 target/source display를 보존하는 patch command가 필요하다.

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
