# Task 008. WYSIWYG Table Cell Edit Bridge

## 1. Task Purpose

- [x] 이 태스크의 목적은 WYSIWYG table cell blur edit가 Markdown table source의 해당 cell만 변경하게 하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 3. WYSIWYG Surface 구현 중 table cell edit 목표에 기여한다.
- [x] 이 태스크 완료 후 사용자는 WYSIWYG 표의 body cell을 직접 수정할 수 있고, Markdown table alignment row와 다른 cell은 보존되어야 한다.

## 2. Current Context

- [x] Task 003에서 table block parser가 headers, alignments, rows를 반환한다.
- [x] Task 004에서 table block이 WYSIWYG surface에 HTML table로 렌더링된다.
- [x] Task 006에서 heading/paragraph edit bridge가 추가되었다.
- [x] Task 007에서 checklist toggle bridge가 추가되었다.

## 3. Scope

### Included

- [x] `packages/editor`에 table body cell edit pure function을 추가한다.
- [x] React WYSIWYG table body cell에 contentEditable blur bridge를 추가한다.
- [x] cell edit 결과는 `callbacks.onBodyChange(nextBody)`로만 전달한다.

### Excluded

- [x] table header edit는 이번 태스크에서 구현하지 않는다.
- [x] row/column add/remove는 이번 태스크에서 구현하지 않는다.
- [x] table alignment edit는 이번 태스크에서 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: table cell edit pure function.
- [x] 입력: body, table block source range, expected source text, row index, cell index, replacement text.
- [x] 출력: 해당 body row cell만 변경한 next body.
- [x] 성공 조건: header, alignment row, 다른 cells는 보존된다.
- [x] 실패 조건: stale range에서 body를 변경한다.

### Functional Unit 2

- [x] 구현할 기능: WYSIWYG table cell blur UI.
- [x] 입력: table body cell blur text.
- [x] 출력: `onBodyChange(nextBody)` 호출.
- [x] 성공 조건: cell은 contentEditable이며 한국어 aria-label을 가진다.
- [x] 실패 조건: save, Tauri command, projection command를 직접 호출한다.

### Functional Unit 3

- [x] 구현할 기능: source-safe cell escaping.
- [x] 입력: cell text with `|`.
- [x] 출력: Markdown table cell에서 pipe가 escaped 된다.
- [x] 성공 조건: table structure가 깨지지 않는다.
- [x] 실패 조건: raw pipe 때문에 cell count가 변한다.

## 5. Architecture Notes

- [x] 변경되는 계층은 `packages/editor`, React UI boundary, UI tests다.
- [x] 도메인, 유스케이스, 인프라, Rust/Tauri command는 변경하지 않는다.
- [x] table edit 계산은 pure function으로 작성한다.
- [x] React table component는 `onBodyChange`와 optional `onOpenPlainTextEditor`만 사용한다.
- [x] 외부 I/O를 추가하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] table edit 가능 범위는 body cell로 제한하고 테스트 계약으로 고정한다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] localStorage/sessionStorage를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] table cell text나 문서 본문을 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] stale source 원문을 기록하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 table edit 결과를 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크는 table edit result union만 사용한다.
- [x] `Applied`와 `Rejected`를 명시적으로 분기한다.
- [x] stale reject 시 body 변경을 수행하지 않는다.
- [x] 복잡한 editor session 상태머신은 후속 Phase 5에서 정의한다.
- [x] boolean flag 조합을 추가하지 않는다.
- [x] 상태 전이는 callback 결과로 테스트한다.

## 9. TDD Plan

- [x] 실패하는 editor pure function test를 먼저 작성한다.
- [x] 실패하는 React table cell edit callback test를 작성한다.
- [x] 정상 케이스: first body row, second cell edit가 해당 cell만 바꾼다.
- [x] 정상 케이스: replacement text의 pipe가 escaped 된다.
- [x] 실패 케이스: stale expected source는 `WYSIWYG_MARKDOWN_STALE_RANGE`로 reject된다.
- [x] 경계값: out-of-range row/cell index는 invalid range error로 reject된다.
- [x] 외부 의존성은 fake callbacks로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 helper 중복을 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `packages/editor/src/index.ts`에 table cell edit function을 추가한다.
- [x] React table body cell에 contentEditable blur bridge를 추가한다.
- [x] table edit bridge에서 editor pure function을 사용한다.
- [x] stale reject fallback을 연결한다.
- [x] 계층 간 의존성을 확인한다.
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
  - `packages/editor`에 stale-safe table body cell edit pure function을 추가했다.
  - WYSIWYG table body cell에 contentEditable blur bridge를 추가했다.
  - table cell edit는 header와 alignment row, 다른 cell을 보존하고 pipe 문자를 escaped Markdown cell로 변환한다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`
  - `packages/editor/src/index.ts`
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `.tasks/task008.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`: 8 pass, 0 fail.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 40 pass, 0 fail.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 125 pass, 0 fail.
- [x] 검증한 항목을 기록한다.
  - table edit는 save, Tauri, projection command를 직접 호출하지 않는다.
  - stale/invalid table edit는 body를 변경하지 않는다.
  - WYSIWYG 화면에서 Markdown alignment row가 사용자-facing table content로 노출되지 않는다.
  - 새 환경 설정, 로그, 외부 I/O를 추가하지 않았다.
- [x] 남은 위험 요소를 기록한다.
  - table header edit, row/column add/remove, alignment edit는 아직 구현되지 않았다.
  - fallback block의 `원문에서 편집` action은 아직 구현되지 않았다.
  - wikilink, markdown link, asset reference inline 표시와 edit는 아직 구현되지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 fallback block별 plain text action과 wikilink/asset reference 표시 계약 중 우선순위를 잡아 구현해야 한다.
  - Phase 5의 dual editor revision guard는 아직 시작하지 않았다.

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
