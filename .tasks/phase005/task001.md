# Task 001. WYSIWYG Editor Baseline Audit

## 1. Task Purpose

- [x] 이 태스크의 목적은 WYSIWYG/Plain Text editor 전환 전에 현재 editor, authoring, CodeMirror, packaged smoke 의존성을 정확히 조사하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 0. Baseline Audit and Tidy First 목표에 기여한다.
- [x] 이 태스크 완료 후 프로젝트는 WYSIWYG 기능 변경 전에 유지해야 할 기존 source editor 계약, 테스트 selector, 저장/자동저장/projection refresh 경로를 명확히 기록한 상태가 되어야 한다.

## 2. Current Context

- [x] `.tasks/plan.md`는 Obsidian 유사 WYSIWYG 기본 편집과 별도 Plain Text editor 창을 최종 목표로 정의한다.
- [x] `AGENTS.md`는 WYSIWYG를 후속 editor milestone으로 취급하되 canonical Markdown source 유지와 CodeMirror presentation adapter 경계를 요구한다.
- [x] 현재 코드베이스에는 `source`, `split`, `preview` 편집 모드와 `CodeMirrorSourceRegion` 기반 source editor가 존재한다.
- [x] 이전 태스크는 없다.
- [x] 현재 확인된 제약 사항: 작업 트리에 이전 단계 변경이 많으므로 이 태스크는 기능 변경 없이 감사, 기록, baseline 검증만 수행한다.

## 3. Scope

### Included

- [x] `DocumentEditorViewMode`, `CodeMirrorSourceRegion`, `mountCodeMirrorDocumentEditor`, `requestCodeMirrorDocumentReplacement` 사용처를 조사한다.
- [x] `authoring-mode-source`, `authoring-mode-split`, `authoring-mode-preview`, `codemirror` selector 의존성을 조사한다.
- [x] 저장/자동저장/projection refresh 관련 baseline 테스트를 실행하고 결과를 기록한다.

### Excluded

- [x] WYSIWYG parser 또는 block model을 구현하지 않는다.
- [x] Plain Text editor dialog를 구현하지 않는다.
- [x] source/split/preview UI를 제거하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: 현재 editor 관련 symbol과 selector 사용처를 조사한다.
- [x] 입력: `rg` 검색 결과.
- [x] 출력: `.tasks/plan.md` Implementation Notes의 사용처 목록.
- [x] 성공 조건: WYSIWYG 전환 시 영향을 받을 파일과 테스트가 기록된다.
- [x] 실패 조건: source editor 또는 packaged smoke 의존성이 누락되지 않았다.

### Functional Unit 2

- [x] 구현할 기능: 관련 baseline 테스트를 실행하고 결과를 기록한다.
- [x] 입력: 기존 Node test files.
- [x] 출력: `.tasks/task001.md` Completion Report와 `.tasks/plan.md` Implementation Notes의 baseline result.
- [x] 성공 조건: 실행한 테스트 명령과 pass/fail 결과가 명확히 기록된다.
- [x] 실패 조건: 테스트 실패 원인이나 실행 불가 사유를 기록하지 않는 문제가 발생하지 않았다.

### Functional Unit 3

- [x] 구현할 기능: 다음 태스크 판단을 수행한다.
- [x] 입력: Phase 0 감사 결과와 baseline test 결과.
- [x] 출력: 다음 태스크 생성 여부와 우선순위 결정.
- [x] 성공 조건: 최종 목표 미달성 여부와 다음 우선 작업이 기록된다.
- [x] 실패 조건: 검증 없이 다음 구현 태스크를 생성하지 않는다.

## 5. Architecture Notes

- [x] 변경되는 계층은 문서 계획 계층이다. 제품 코드 동작은 변경하지 않는다.
- [x] 도메인, 유스케이스, 어댑터, 인프라 책임은 변경하지 않는다.
- [x] 의존성 방향은 변경하지 않는다.
- [x] 외부 시스템 접근은 수행하지 않는다.
- [x] 새 인터페이스, 포트, 어댑터를 정의하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값은 읽지 않는다.
- [x] 최초 수신 이후 환경 값을 전역 상수처럼 사용하지 않는다.
- [x] 환경 값 전달 구조를 변경하지 않는다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않는다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 문서 본문, source range 주변 문자열, 파일 경로를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 활성화 조건과 마스킹 기준이 필요한 변경을 만들지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 결과는 task 문서에만 기록한다.

## 8. State Machine Requirements

- [x] 이 태스크 자체에는 새 runtime 상태머신이 필요하지 않다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 관리하지 않는다.
- [x] Phase 0 조사 결과로 기존 boolean mode 조건을 기록한다.
- [x] 다음 phase에서 필요한 editor state machine 후보를 식별한다.
- [x] 실패 상태와 종료 상태는 task completion report로 기록한다.
- [x] 상태 전이 구현은 수행하지 않는다.

## 9. TDD Plan

- [x] 이 태스크는 기능 구현 태스크가 아니므로 새 실패 테스트를 작성하지 않는다.
- [x] 테스트 대상은 기존 authoring, route, projection, smoke contract다.
- [x] 정상 케이스는 기존 테스트 pass로 확인한다.
- [x] 실패 케이스는 baseline 실패가 없어 기록할 원인이 없다.
- [x] 경계값 테스트는 이번 태스크에서 추가하지 않는다.
- [x] 외부 의존성은 기존 테스트의 fake/contract 구조를 사용한다.
- [x] 설정 값 전달 방식 테스트는 기존 contract에 의존한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 상태 전이는 구현하지 않는다.
- [x] 테스트를 통과하는 최소 구현은 문서 기록 갱신이다.
- [x] 테스트 통과 후 구조 정리는 수행하지 않는다.

## 10. Implementation Checklist

- [x] 태스크 파일을 먼저 작성한다.
- [x] `.tasks/plan.md`와 `AGENTS.md`를 읽는다.
- [x] 현재 editor 관련 symbol 사용처를 조사한다.
- [x] `.tasks/plan.md` Implementation Notes를 실제 조사 결과로 업데이트한다.
- [x] 관련 baseline 테스트를 실행한다.
- [x] 계층 간 의존성이 변경되지 않았는지 확인한다.
- [x] 외부 의존성이 추가되지 않았는지 확인한다.
- [x] 설정 값 전달 방식이 변경되지 않았는지 확인한다.
- [x] 로그가 추가되지 않았는지 확인한다.
- [x] task completion report를 업데이트한다.

## 11. Validation Checklist

- [x] Phase 0 기능 요구사항이 충족되었다.
- [x] 실행 가능한 baseline 테스트 결과가 기록되었다.
- [x] 새 실패 테스트가 필요 없는 감사 태스크임을 기록했다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스 입력/출력 계약을 변경하지 않았다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 추가되지 않았다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름을 새 플래그 조합으로 추가하지 않았다.
- [x] 기능 변경과 정리 작업을 섞지 않았다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - Phase 0 감사 태스크를 생성하고 `.tasks/plan.md` Implementation Notes에 editor/source/smoke 영향 범위를 기록했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - 생성: `.tasks/task001.md`
  - 수정: `.tasks/plan.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - 명령: `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`
  - 결과: 111 tests, 111 pass, 0 fail, 0 skipped.
- [x] 검증한 항목을 기록한다.
  - `DocumentEditorViewMode`, `CodeMirrorSourceRegion`, CodeMirror mount/replacement helper, source/split/preview action selectors, packaged smoke source host dependency를 확인했다.
- [x] 남은 위험 요소를 기록한다.
  - packaged smoke는 현재 기본 화면의 `[data-codemirror-host="mounted"]`에 의존한다. Plain Text dialog 전환 시 smoke helper를 함께 갱신해야 한다.
  - `DocumentEditorViewMode`는 `packages/ui`에 source/preview/split 타입으로 남아 있어 Phase 1에서 legacy 격리가 필요하다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Phase 1은 WYSIWYG placeholder와 `원문 편집` action 계약을 추가하되 source editor fallback을 깨지 않아야 한다.

## 13. Next Task Decision Hook

이 태스크 완료 후 반드시 다음 판단을 수행한다.

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다. WYSIWYG 기본 편집과 Plain Text dialog는 아직 구현되지 않았다.
- [x] 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업은 Phase 1 editor mode contract 정리다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task002.md`로 결정한다.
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
