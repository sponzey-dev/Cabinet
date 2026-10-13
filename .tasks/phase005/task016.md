# Task 016. React WYSIWYG Edit Session Guard Wiring

## 1. Task Purpose

- [x] 이 태스크의 목적은 React WYSIWYG block edit path가 lower-level patch result를 바로 `onBodyChange`로 내보내지 않고, Task 015의 synchronization session guard를 통과하도록 만드는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5와 Phase 6의 WYSIWYG/plain text deterministic synchronization 목표에 기여한다.
- [x] 이 태스크 완료 후 heading, paragraph, checklist, table cell edit는 snapshot revision을 base revision으로 사용해 fresh patch만 canonical body change로 전달해야 한다.

## 2. Current Context

- [x] Task 015에서 `packages/editor`에 `createWysiwygPlainTextSyncSession`, `applyWysiwygPatchToSyncSession`, `applyPlainTextEditorChangeToSyncSession`을 추가했다.
- [x] `apps/desktop/src/react_document_authoring_workbench.ts`의 WYSIWYG edit helpers는 아직 `applyWysiwygMarkdownBlockTextEdit`, checklist, table patch result를 직접 확인하고 `callbacks.onBodyChange(result.nextBody)`를 호출함을 확인했다.
- [x] React presenter는 snapshot `revision`을 알고 있으므로 WYSIWYG edit event에 base revision을 줄 수 있다.
- [x] 이 태스크는 저장 controller, Tauri transport, CodeMirror runtime을 변경하지 않는다.

## 3. Scope

### Included

- [x] React WYSIWYG edit helper가 synchronization session guard를 사용하도록 변경한다.
- [x] heading/paragraph, checklist, table cell edit가 같은 guard helper를 경유하도록 통일한다.
- [x] desktop React tests에 static contract와 user edit regression을 추가한다.

### Excluded

- [x] `DesktopDocumentAuthoringController` 저장 로직은 변경하지 않는다.
- [x] plain text modal CodeMirror runtime은 변경하지 않는다.
- [x] stale event를 UI에서 자동 merge하는 기능은 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: guarded WYSIWYG patch helper.
- [x] 입력: body, document id, base revision, patch producer.
- [x] 출력: fresh patch면 `onBodyChange(nextBody)`, rejected patch면 `onOpenPlainTextEditor`.
- [x] 성공 조건: helper가 `applyWysiwygPatchToSyncSession`을 사용한다.
- [x] 실패 조건: block handlers가 직접 `result.nextBody`를 callback에 전달한다.

### Functional Unit 2

- [x] 구현할 기능: block handlers wiring.
- [x] 입력: heading/paragraph blur, checklist toggle click, table cell blur.
- [x] 출력: 각 handler가 snapshot revision과 document id를 guard helper에 전달한다.
- [x] 성공 조건: 기존 사용자 edit tests가 동일하게 통과한다.
- [x] 실패 조건: edit callback이 동작하지 않거나 raw source가 노출된다.

### Functional Unit 3

- [x] 구현할 기능: static boundary contract.
- [x] 입력: React authoring workbench source.
- [x] 출력: `applyWysiwygPatchToSyncSession` import/use exists, direct success `callbacks.onBodyChange(result.nextBody)` pattern absent.
- [x] 성공 조건: future regressions fail tests.
- [x] 실패 조건: lower-level patch result is again emitted directly.

## 5. Architecture Notes

- [x] 변경 계층은 React desktop presenter와 tests다.
- [x] editor session guard는 `packages/editor`의 순수 함수로 유지한다.
- [x] React component는 save/history/restore/projection을 직접 호출하지 않는다.
- [x] WYSIWYG edit는 여전히 `callbacks.onBodyChange(nextBody)` 하나로 canonical body path에 들어간다.
- [x] 외부 파일시스템, 네트워크, 환경 변수, logger 접근을 추가하지 않는다.
- [x] 문서 본문과 source range 원문을 로그로 남기지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] WYSIWYG guard 활성화를 feature flag로 만들지 않는다.
- [x] base revision guard는 항상 적용한다.
- [x] 런타임 중간 설정 변경 경로를 만들지 않는다.
- [x] 전역 singleton을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] patch text와 문서 본문을 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] future debug log가 필요하면 revision/error code만 기록해야 한다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 검증한다.

## 8. State Machine Requirements

- [x] React handler는 Task 015의 editor session state를 사용한다.
- [x] stale/rejected patch는 plain text editor fallback으로 이어진다.
- [x] `isWysiwyg`/`isPlainText` boolean 조합을 추가하지 않는다.
- [x] 저장 state machine은 변경하지 않는다.
- [x] route state와 editor dialog state를 섞지 않는다.
- [x] 상태 전이의 검증은 editor test와 React static contract로 수행한다.

## 9. TDD Plan

- [x] 실패하는 React static contract test를 먼저 작성한다.
- [x] 정상 케이스: WYSIWYG edit still calls `onBodyChange` for fresh patch.
- [x] 정상 케이스: React source imports and uses `applyWysiwygPatchToSyncSession`.
- [x] 실패 케이스: direct `callbacks.onBodyChange(result.nextBody)` pattern remains absent.
- [x] 외부 의존성은 사용하지 않는다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 관련 editor/desktop tests를 실행한다.

## 10. Implementation Checklist

- [x] React workbench static contract test를 먼저 추가한다.
- [x] 실패하는 테스트를 확인한다.
- [x] editor sync session functions를 React workbench에 import한다.
- [x] `applyGuardedWysiwygPatch` helper를 추가한다.
- [x] heading/paragraph blur handler를 guard helper로 변경한다.
- [x] checklist toggle handler를 guard helper로 변경한다.
- [x] table cell blur handler를 guard helper로 변경한다.
- [x] 기존 WYSIWYG edit tests가 통과하는지 확인한다.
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
- [x] 로그가 추가되지 않았다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - React WYSIWYG heading/paragraph, checklist, table cell edit handlers가 `applyGuardedWysiwygPatch` helper를 경유하도록 변경했다.
  - helper는 `createWysiwygPlainTextSyncSession`과 `applyWysiwygPatchToSyncSession`을 사용하고, snapshot revision을 base revision으로 전달한다.
  - patch rejection은 canonical body를 변경하지 않고 plain text editor fallback을 연다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `.tasks/task016.md`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts` -> 46 pass.
  - `node --test --experimental-strip-types packages/editor/tests/wysiwyg_markdown_presentation_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_document_authoring_controller_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts` -> 99 pass.
- [x] 검증한 항목을 기록한다.
  - React source imports and uses synchronization session guard.
  - direct `callbacks.onBodyChange(result.nextBody)` pattern is absent.
  - existing WYSIWYG edit interactions still produce canonical body changes.
  - no configuration/logging/environment access was added.
- [x] 남은 위험 요소를 기록한다.
  - UI stale patch rejection cannot be fully simulated without a stateful browser interaction harness; pure editor session tests cover the state transition, React static contract covers wiring.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 release evidence catalog/smoke naming이 현재 WYSIWYG/plain text 목표와 일치하는지 정리해야 한다.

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
