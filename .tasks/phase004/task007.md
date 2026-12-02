# Task 007. 문서 편집 서식 툴바 Penpot 계약 적용

## 1. Task Purpose

- [x] 문서 편집 화면 상단 툴바가 Penpot 20260721의 서식 아이콘 순서와 터치 타깃 기준을 따르도록 만든다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 4 `Document / Focused Authoring` 중 editor toolbar icon order와 44x44px control target에 기여한다.
- [x] 완료 후 문서 화면에는 `heading`, `bold`, `italic`, `link`, `list`, `checklist`, `table` 순서의 아이콘 서식 명령이 노출되고, 각 명령은 접근성 라벨과 명시적 callback 경계를 가진다.

## 2. Current Context

- [x] 현재 문서 편집 화면은 원문/나란히/미리보기 모드 전환만 상단 툴바에 제공한다.
- [x] Task 006에서 문서 breadcrumb에서 불필요한 상위 노출을 제거했다.
- [x] Penpot 20260721 계획에는 문서 편집 툴바의 아이콘 순서와 최소 44px 타깃이 명시되어 있다.
- [x] 현재 태스크는 실제 Markdown 서식 삽입 로직까지 확장하지 않고, UI/Presenter 경계와 시각 계약을 먼저 고정한다.

## 3. Scope

### Included

- [x] 문서 편집 화면에 Penpot 순서의 서식 아이콘 버튼을 추가한다.
- [x] 서식 버튼의 callback interface를 UI presenter 경계에 명시한다.
- [x] 서식 버튼의 44x44px 최소 타깃과 icon-only accessible label 계약을 테스트한다.

### Excluded

- [x] CodeMirror 본문 변환 명령 구현은 이번 태스크에서 다루지 않는다.
- [x] Markdown parser, 문서 저장, diff, attachment, graph 기능은 변경하지 않는다.
- [x] Penpot 20260721의 모든 화면 전체 적용은 후속 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 문서 서식 툴바를 렌더링한다.
- [x] 입력은 `DesktopDocumentAuthoringWorkbenchCallbacks.onFormatCommand` 존재 여부와 현재 snapshot이다.
- [x] 출력은 `data-action="format-heading|format-bold|..."`를 가진 icon-only button 목록이다.
- [x] callback이 없으면 명령 실행 대신 disabled 상태로 렌더링해 숨겨진 동작을 만들지 않는다.

### Functional Unit 2

- [x] 서식 명령 callback을 명시적 presenter 경계로 노출한다.
- [x] 입력은 사용자가 클릭한 `DocumentFormattingCommand`다.
- [x] 출력은 `onFormatCommand(command)` 호출이다.
- [x] callback이 없거나 disabled 상태이면 명령을 호출하지 않는다.

### Functional Unit 3

- [x] 서식 버튼의 시각/접근성 계약을 CSS와 테스트로 고정한다.
- [x] 입력은 `styles.css`의 `.formatting-command` 규칙이다.
- [x] 출력은 최소 44px 크기, icon 중심 정렬, 접근성 라벨 유지다.
- [x] 규칙이 빠지면 shared shell visual contract test가 실패해야 한다.

## 5. Architecture Notes

- [x] 변경 계층은 React presenter와 CSS, presenter test로 제한한다.
- [x] 도메인과 유스케이스 계층은 변경하지 않는다.
- [x] CodeMirror 조작은 후속 태스크에서 adapter 또는 명시적 editor command 경계로 연결한다.
- [x] 외부 시스템 접근은 없다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 새 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] 런타임 설정 변경을 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 단순 UI 렌더링 태스크이므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] 현장 확인용 디버그 로그가 필요하지 않다.

### Development Log

- [x] 개발 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 상태머신이 필요하지 않다.
- [x] 서식 명령은 단일 사용자 action dispatch이며 복잡한 상태 전이를 포함하지 않는다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] 서식 버튼 순서, 접근성 라벨, callback dispatch를 테스트한다.
- [x] CSS 44px 최소 타깃 테스트를 작성한다.
- [x] 외부 의존성은 없다.
- [x] 설정 값 전달 방식 테스트는 변경 대상이 없어 불필요함을 기록한다.
- [x] 로그 정책 검증은 로그 미추가로 검증한다.
- [x] 상태 전이가 없어 상태 전이 테스트를 작성하지 않는다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 필요한 로그가 없음을 확인한다.
- [x] 상태 관리가 필요하지 않음을 확인한다.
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
- [x] 복잡한 흐름이 없어 상태머신이 필요하지 않다.
- [x] 기능 변경과 정리 작업을 작게 유지했다.

## 12. Completion Report

- [x] 수행한 변경 사항: 문서 편집 화면에 Penpot 20260721 순서의 서식 아이콘 툴바를 추가하고, callback 경계와 44px 시각 계약을 테스트로 고정했다.
- [x] 생성하거나 수정한 파일: `.tasks/task007.md`, `apps/desktop/src/react_document_authoring_workbench.ts`, `apps/desktop/public/styles.css`, `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`, `apps/desktop/tests/shared_shell_visual_contract_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/shared_shell_visual_contract_tests.ts apps/desktop/tests/penpot_20260721_design_contract_tests.ts` 통과.
- [x] 검증한 항목: 버튼 순서, 접근성 라벨, callback dispatch, disabled fallback, 44px 최소 타깃, 도메인/유스케이스 무변경.
- [x] 남은 위험 요소: 실제 CodeMirror 본문 서식 삽입은 아직 연결되지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용: 서식 명령을 CodeMirror adapter command로 연결하고, 본문 변경/저장 상태 전이를 검증한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task008.md`로 결정한다.
- [ ] 다음 태스크를 `task008.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
