# Task 015. WYSIWYG Plain Text Synchronization Session

## 1. Task Purpose

- [x] 이 태스크의 목적은 WYSIWYG block patch와 plain text source change가 같은 Markdown body를 수정할 때 data loss를 막는 순수 editor session contract를 추가하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5 Dual Editor Synchronization and Conflict Policy에 기여한다.
- [x] 이 태스크 완료 후 WYSIWYG patch는 base revision guard를 통과해야만 적용되고, plain text 변경 뒤 stale WYSIWYG patch는 body를 변경하지 않아야 한다.

## 2. Current Context

- [x] Task 014에서 shared UI authoring model의 legacy source/split/preview mode 계약을 제거했다.
- [x] `packages/editor`에는 `RevisionSafeEditorSession`과 WYSIWYG source range patch 함수가 존재한다.
- [x] 현재 WYSIWYG patch 함수는 source range freshness는 검증하지만, plain text 변경으로 증가한 authoring revision과 WYSIWYG patch base revision을 비교하는 명시적 session contract가 없다.
- [x] React layer는 block edit를 `onBodyChange(nextBody)`로 전달하지만, 순수 editor 계층에서 stale patch 정책을 독립 테스트하기 어렵다.

## 3. Scope

### Included

- [x] `packages/editor`에 WYSIWYG/plain text synchronization session type과 constructor를 추가한다.
- [x] plain text change는 current body를 바꾸고 revision을 1 증가시키는 순수 함수를 추가한다.
- [x] WYSIWYG patch command는 base revision이 현재 revision과 같을 때만 body를 바꾸고, 불일치 시 `EDITOR_PATCH_STALE`로 거부하는 순수 함수를 추가한다.

### Excluded

- [x] React workbench wiring 변경은 이번 태스크에서 하지 않는다.
- [x] CodeMirror runtime, Tauri adapter, 저장 controller는 이번 태스크에서 변경하지 않는다.
- [x] 동시 편집 자동 merge는 이번 태스크에서 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: synchronization session 생성.
- [x] 입력: `documentId`, `body`, optional `revision`.
- [x] 출력: current body, monotonically tracked revision, editor state `Idle`.
- [x] 성공 조건: 생성된 session이 외부 I/O 없이 순수 데이터로 표현된다.
- [x] 실패 조건: session이 React, CodeMirror, DOM, Tauri 타입을 import한다.

### Functional Unit 2

- [x] 구현할 기능: plain text source change 적용.
- [x] 입력: session과 next Markdown body.
- [x] 출력: body가 바뀌면 revision이 1 증가하고 active editor state는 `PlainTextEditing`이 된다.
- [x] 성공 조건: 같은 body 입력은 revision을 증가시키지 않는다.
- [x] 실패 조건: 동일 body 입력이 불필요한 dirty revision을 만든다.

### Functional Unit 3

- [x] 구현할 기능: WYSIWYG patch command 적용.
- [x] 입력: session, base revision, patch result producer.
- [x] 출력: base revision 일치 시 body/revision 갱신, 불일치 시 `EDITOR_PATCH_STALE`.
- [x] 성공 조건: plain text 변경 뒤 과거 revision의 WYSIWYG patch는 body를 변경하지 않는다.
- [x] 실패 조건: stale patch가 body를 덮어쓴다.

## 5. Architecture Notes

- [x] 변경 계층은 `packages/editor` domain-like presentation model과 tests다.
- [x] 이 session은 React/CodeMirror/Tauri adapter에 의존하지 않는다.
- [x] 외부 파일시스템, 네트워크, 환경 변수, logger 접근을 추가하지 않는다.
- [x] 저장, history, diff, restore usecase는 WYSIWYG session type을 알지 못한다.
- [x] WYSIWYG command는 canonical Markdown body patch로만 귀결된다.
- [x] patch producer는 기존 `applyWysiwygMarkdownBlockTextEdit`, checklist, table patch 결과를 감쌀 수 있어야 한다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] conflict policy를 runtime 설정으로 분기하지 않는다.
- [x] base revision guard는 항상 적용한다.
- [x] 런타임 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] 전역 singleton을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 문서 본문, patch text, source range 원문을 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 후속 adapter가 필요할 경우에도 revision number와 error code만 기록해야 한다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 동작을 검증한다.

## 8. State Machine Requirements

- [x] 상태 목록은 `Idle`, `PlainTextEditing`, `WysiwygEditing`, `PatchRejected`, `RecoveryRequired`로 정의한다.
- [x] 이벤트는 `PlainTextChanged`, `WysiwygPatchRequested`, `WysiwygPatchApplied`, `WysiwygPatchRejected`로 표현한다.
- [x] stale patch는 `PatchRejected` 상태와 `EDITOR_PATCH_STALE` error code를 남긴다.
- [x] invalid patch result는 `PatchRejected` 상태와 원 patch error code를 보존한다.
- [x] 상태 전이는 순수 함수로 테스트 가능해야 한다.
- [x] boolean flag 조합으로 active editor를 관리하지 않는다.

## 9. TDD Plan

- [x] 실패하는 `packages/editor` test를 먼저 작성한다.
- [x] 정상 케이스: plain text edit increments revision and keeps canonical body.
- [x] 정상 케이스: WYSIWYG patch with matching base revision updates body and increments revision.
- [x] 실패 케이스: WYSIWYG patch with stale base revision does not change body and returns `EDITOR_PATCH_STALE`.
- [x] 실패 케이스: underlying WYSIWYG source range rejection preserves body and exposes stable error code.
- [x] 외부 의존성은 사용하지 않는다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 전체 관련 editor/desktop tests를 실행한다.

## 10. Implementation Checklist

- [x] test file 또는 기존 WYSIWYG presentation test에 실패 테스트를 추가한다.
- [x] 실패하는 테스트를 확인한다.
- [x] synchronization session type과 state type을 추가한다.
- [x] `createWysiwygPlainTextSyncSession`을 추가한다.
- [x] `applyPlainTextEditorChangeToSyncSession`을 추가한다.
- [x] `applyWysiwygPatchToSyncSession`을 추가한다.
- [x] stale revision과 invalid patch를 구분한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 로그와 설정 접근이 추가되지 않았는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준을 위반하지 않는다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - `packages/editor`에 WYSIWYG/plain text synchronization session contract를 추가했다.
  - plain text change는 body 변경 시 revision을 증가시키고 `PlainTextEditing` 상태로 전이한다.
  - WYSIWYG patch는 base revision이 현재 revision과 일치해야 적용되며 stale patch는 `EDITOR_PATCH_STALE`로 거부된다.
  - underlying block patch error는 body 변경 없이 `PatchRejected`와 원 error code로 보존된다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `.tasks/task015.md`
  - `packages/editor/src/index.ts`
  - `packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types packages/editor/tests/wysiwyg_markdown_presentation_tests.ts` -> 13 pass.
  - `node --test --experimental-strip-types packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/editor/tests/revision_safe_editor_session_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_document_authoring_controller_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts` -> 102 pass.
- [x] 검증한 항목을 기록한다.
  - stale WYSIWYG patch does not overwrite body after plain text change.
  - fresh WYSIWYG patch increments revision and updates canonical body.
  - invalid source range patch preserves body and stable error code.
  - editor package still has no React, DOM, CodeMirror runtime dependency.
- [x] 남은 위험 요소를 기록한다.
  - React workbench currently calls lower-level block patch functions directly; 후속 태스크에서 이 session contract를 UI boundary에 연결해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 React WYSIWYG edit path가 base revision/session guard를 사용하는지 또는 최소한 같은 정책을 UI boundary에서 검증하는 작업이어야 한다.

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
