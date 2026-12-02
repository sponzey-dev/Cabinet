# Task 008. 문서 서식 버튼 기본 Markdown 삽입 연결

## 1. Task Purpose

- [x] Task 007에서 노출한 문서 서식 아이콘 버튼이 실제 문서 본문 변경으로 이어지게 만든다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 4 `Document / Focused Authoring` 중 toolbar action과 CodeMirror authoring flow의 연결 목표에 기여한다.
- [x] 완료 후 사용자가 문서 화면에서 서식 버튼을 누르면 기본 Markdown 조각이 문서 본문에 삽입되고 기존 저장 상태 전이 흐름을 사용한다.

## 2. Current Context

- [x] 문서 편집 UI에는 `heading`, `bold`, `italic`, `link`, `list`, `checklist`, `table` 아이콘 버튼이 있다.
- [x] 버튼은 `onFormatCommand(command)` callback 경계까지만 연결되어 있고, desktop entry의 실제 authoring controller에는 아직 연결되지 않았다.
- [x] CodeMirror adapter는 현재 본문 전체 교체와 change event를 처리하지만, toolbar에서 editor selection을 직접 제어하는 경계는 아직 없다.
- [x] 이번 태스크는 선택 영역 기반 세밀한 편집이 아니라 기본 Markdown 삽입 동작을 우선 연결한다.

## 3. Scope

### Included

- [x] editor 패키지에 framework-free Markdown formatting command helper를 추가한다.
- [x] desktop entry의 `onFormatCommand`를 authoring controller의 `changeContent` 흐름에 연결한다.
- [x] 서식 명령이 본문 변경과 dirty save state로 이어지는 테스트를 추가한다.

### Excluded

- [x] CodeMirror selection range 기반 wrap/replace 명령은 이번 태스크에서 다루지 않는다.
- [x] 저장 API, version history, diff, attachment, graph projection은 변경하지 않는다.
- [x] toolbar 버튼의 시각 디자인은 Task 007 결과를 유지한다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] `applyMarkdownFormattingCommand(body, command)`를 editor 계층에 추가한다.
- [x] 입력은 현재 Markdown body와 formatting command다.
- [x] 출력은 body 끝에 안전한 기본 Markdown snippet이 삽입된 새 body다.
- [x] 알 수 없는 command는 TypeScript union으로 차단하고 런타임 전역 설정에 의존하지 않는다.

### Functional Unit 2

- [x] desktop entry의 `onFormatCommand`가 helper 결과를 authoring controller에 전달한다.
- [x] 입력은 React presenter가 전달한 command다.
- [x] 출력은 `setAuthoringSnapshot(authoringController.changeContent(nextBody))` 호출이다.
- [x] 문서가 열려 있지 않으면 아무 write도 수행하지 않는다.

### Functional Unit 3

- [x] 테스트로 editor helper와 desktop entry callback 연결을 검증한다.
- [x] 입력은 대표 command와 source file contract다.
- [x] 출력은 deterministic body와 source-level callback wiring 확인이다.
- [x] 로그, 설정, 외부 I/O가 추가되지 않았음을 확인한다.

## 5. Architecture Notes

- [x] Markdown snippet 생성은 `packages/editor`에 둔다.
- [x] React presenter는 command만 전달하고 Markdown 변환 규칙을 가지지 않는다.
- [x] desktop entry는 composition/root adapter로서 callback을 controller에 연결한다.
- [x] 도메인/유스케이스/저장 인프라는 변경하지 않는다.
- [x] 외부 시스템 접근과 환경 변수 접근은 없다.

## 6. Configuration Rules

- [x] 새 설정 파일을 만들지 않는다.
- [x] 환경 값을 읽거나 중간 변경하지 않는다.
- [x] helper는 모든 입력을 명시적 인자로 받는다.

## 7. Logging Requirements

### Product Log

- [x] 본문 편집 UI action은 기존 저장 상태 흐름으로 추적되므로 별도 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] 현장 디버그 로그가 필요하지 않다.

### Development Log

- [x] 개발 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] 문서 dirty/save 상태는 기존 `DocumentSaveCoordinator` 상태머신을 그대로 사용한다.

## 9. TDD Plan

- [x] 실패하는 editor helper 테스트를 먼저 작성한다.
- [x] desktop entry source contract 테스트를 먼저 작성한다.
- [x] 정상 케이스로 command별 snippet 삽입을 검증한다.
- [x] 경계값으로 빈 body와 기존 body의 구분자 삽입을 검증한다.
- [x] 외부 의존성은 없다.
- [x] 설정 값 전달 방식 테스트는 helper 인자 기반으로 검증한다.
- [x] 로그 정책 검증은 로그 미추가로 검증한다.
- [x] 상태 전이는 기존 save coordinator 테스트 범위를 재사용한다.
- [x] 최소 구현 후 관련 테스트를 실행한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 새 로그가 없음을 확인한다.
- [x] 기존 상태머신을 우회하지 않는지 확인한다.
- [x] 중복과 구조 문제를 정리한다.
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
- [x] 복잡한 흐름이 기존 명시적 상태머신을 사용한다.
- [x] 리팩터링과 기능 변경을 작게 유지했다.

## 12. Completion Report

- [x] 수행한 변경 사항: editor 패키지에 기본 Markdown formatting helper를 추가하고 desktop entry의 서식 callback을 authoring controller change flow에 연결했다.
- [x] 생성하거나 수정한 파일: `.tasks/task008.md`, `packages/editor/src/index.ts`, `packages/editor/tests/source_editing_command_tests.ts`, `apps/desktop/src/desktop_entry.ts`, `apps/desktop/tests/desktop_entry_source_contract_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types packages/editor/tests/source_editing_command_tests.ts apps/desktop/tests/desktop_entry_source_contract_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts` 통과.
- [x] 검증한 항목: command별 snippet, 빈/기존 body 삽입 구분자, desktop entry callback wiring, 설정/로그/외부 I/O 미추가.
- [x] 남은 위험 요소: 현재는 selection 기반 삽입이 아니라 body 끝에 기본 snippet을 삽입한다.
- [x] 후속 태스크에서 이어받아야 할 내용: CodeMirror selection 기반 inline wrap/replace event boundary를 설계하고 실제 cursor 위치 삽입으로 개선한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task009.md`로 결정한다.
- [ ] 다음 태스크를 `task009.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
