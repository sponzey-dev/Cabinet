# Task 009. WYSIWYG Fallback Block Plain Text Action

## 1. Task Purpose

- [x] 이 태스크의 목적은 WYSIWYG에서 직접 편집할 수 없는 fallback block마다 `원문에서 편집` action을 제공하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 3과 Phase 7의 fallback block UX 목표에 기여한다.
- [x] 이 태스크 완료 후 raw HTML 또는 unsupported Markdown block은 원문을 노출하지 않고, 사용자는 block-local action으로 plain text editor를 열 수 있어야 한다.

## 2. Current Context

- [x] Task 004에서 raw HTML은 fallback block으로 렌더링된다.
- [x] Task 005에서 plain text editor modal shell이 추가되었다.
- [x] 현재 fallback block은 안전 문구만 표시하고 block-local `원문에서 편집` action을 제공하지 않는다.
- [x] unsupported block을 편집 가능한 것처럼 표시하면 AGENTS prohibited pattern을 위반한다.

## 3. Scope

### Included

- [x] fallback block에 `원문에서 편집` action button을 추가한다.
- [x] button은 `callbacks.onOpenPlainTextEditor`만 호출한다.
- [x] fallback block은 raw source text, document ID, version ID, file path를 노출하지 않는다.

### Excluded

- [x] unsupported Markdown block parser 확대는 이번 태스크에서 하지 않는다.
- [x] fallback source range focusing은 이번 태스크에서 하지 않는다.
- [x] plain text modal 내부 cursor positioning은 이번 태스크에서 하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: fallback block action render.
- [x] 입력: `WysiwygMarkdownFallbackBlock`.
- [x] 출력: `data-action="edit-wysiwyg-fallback-in-source"` button.
- [x] 성공 조건: button label과 aria-label이 한국어로 일관된다.
- [x] 실패 조건: raw fallback source text가 사용자-facing UI에 노출된다.

### Functional Unit 2

- [x] 구현할 기능: plain text editor callback bridge.
- [x] 입력: fallback action click.
- [x] 출력: `callbacks.onOpenPlainTextEditor` 호출.
- [x] 성공 조건: body, save, Tauri, projection command를 직접 호출하지 않는다.
- [x] 실패 조건: fallback action이 별도 source of truth를 만든다.

### Functional Unit 3

- [x] 구현할 기능: disabled-safe behavior.
- [x] 입력: `onOpenPlainTextEditor` callback undefined.
- [x] 출력: button disabled.
- [x] 성공 조건: unavailable action이 click handler 없이 disabled 된다.
- [x] 실패 조건: undefined callback을 호출한다.

## 5. Architecture Notes

- [x] 변경되는 계층은 React UI boundary와 UI tests다.
- [x] 도메인, 유스케이스, 인프라, Rust/Tauri command는 변경하지 않는다.
- [x] fallback action은 `onOpenPlainTextEditor` callback만 사용한다.
- [x] 외부 I/O를 추가하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.
- [x] raw fallback source를 data attribute 또는 log에 넣지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] fallback action은 기본 UI 계약으로 제공한다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] localStorage/sessionStorage를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] fallback source text나 문서 본문을 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] fallback reason 외에 원문을 기록하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 fallback UI를 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크는 editor state machine을 변경하지 않는다.
- [x] fallback action은 plain text modal open event로 이어지는 단순 UI event다.
- [x] 복잡한 boolean flag 조합을 추가하지 않는다.
- [x] 실패 상태는 undefined callback 시 disabled 상태로 표현한다.
- [x] body 변경은 수행하지 않는다.
- [x] 상태 전이는 callback 호출 테스트로 검증한다.

## 9. TDD Plan

- [x] 실패하는 React fallback action render/callback test를 먼저 작성한다.
- [x] 정상 케이스: raw HTML fallback block에 `원문에서 편집` button이 렌더링된다.
- [x] 정상 케이스: button click이 `onOpenPlainTextEditor`를 호출한다.
- [x] 실패 케이스: raw `<script>` content는 UI에 노출되지 않는다.
- [x] 경계값: callback이 없으면 button은 disabled다.
- [x] 외부 의존성은 fake callbacks로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 helper 중복을 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] fallback block render에 action button을 추가한다.
- [x] callback undefined 시 disabled 처리한다.
- [x] raw source 노출이 없는지 확인한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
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
  - WYSIWYG fallback block에 raw source를 표시하지 않는 `원문에서 편집` button을 추가했다.
  - button은 `callbacks.onOpenPlainTextEditor`만 호출하며 callback이 없으면 disabled 상태가 된다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `.tasks/task009.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 41 pass.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 126 pass.
- [x] 검증한 항목을 기록한다.
  - raw `<script>` source가 사용자-facing markup에 노출되지 않는다.
  - fallback action click은 plain text modal open callback만 호출한다.
  - 도메인, 유스케이스, Rust/Tauri, 설정, 로그 변경이 없다.
- [x] 남은 위험 요소를 기록한다.
  - fallback action은 아직 source range focus/cursor positioning을 제공하지 않는다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Phase 3의 wikilink, markdown link, asset reference inline presentation을 구현해야 한다.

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
