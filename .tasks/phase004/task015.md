# Task 015. Global Search Overlay Keyboard Policy 연결

## 1. Task Purpose

- [x] global search overlay가 Escape와 Tab 키를 route별 임시 처리로 다루지 않고 기존 modal keyboard policy를 사용하도록 연결한다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point`와 Phase 10 `Shared Interaction States` 중 keyboard behavior, focus containment, Escape close 기준에 기여한다.
- [x] 완료 후 검색 overlay dialog는 공통 modal keyboard policy를 통해 Escape 닫기와 Tab boundary wrapping을 사용할 수 있다.

## 2. Current Context

- [x] Task 014에서 focus와 `Cmd+K`가 overlay open lifecycle을 사용하게 되었다.
- [x] Navigator overlay는 `role="dialog"`와 close button은 있었지만 `handleModalKeyboard`를 사용하지 않았다.
- [x] 프로젝트에는 이미 `modal_keyboard_policy.ts`와 tests가 존재한다.
- [x] 이번 태스크는 새 keyboard policy를 만들지 않고 기존 policy를 재사용한다.

## 3. Scope

### Included

- [x] Navigator overlay source test에 modal keyboard policy 사용 계약을 추가한다.
- [x] `react_document_navigator.ts`에 `handleModalKeyboard`를 import한다.
- [x] overlay `section[role=dialog]`의 `onKeyDown`에서 Escape/Tab 처리를 공통 policy로 위임한다.

### Excluded

- [x] initial focus target 선택과 deferred focus restoration은 후속 task로 넘긴다.
- [x] Search route 제거 또는 overlay portal 전환은 이번 태스크에서 다루지 않는다.
- [x] 결과 선택 후 document 화면 focus 위치 정책은 후속 task로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] Navigator overlay가 기존 modal keyboard policy를 import한다.
- [x] 입력은 overlay keyboard event다.
- [x] 출력은 `handleModalKeyboard` 호출이다.
- [x] 실패 조건은 Navigator component 내부에서 Tab focus loop를 직접 구현하는 경우다.

### Functional Unit 2

- [x] Escape key는 `callbacks.onSearchEscape(overlay.query)`로 연결한다.
- [x] 입력은 현재 overlay query와 keyboard event다.
- [x] 출력은 기존 close/search escape 흐름이다.
- [x] 실패 조건은 query를 잃거나 닫기 callback 없이 raw route mutation을 수행하는 경우다.

## 5. Architecture Notes

- [x] 변경 계층은 React adapter component다.
- [x] keyboard rule은 shared policy module에 있고 Navigator는 위임만 한다.
- [x] 도메인, 유스케이스, 인프라 계층은 변경하지 않는다.
- [x] 외부 I/O, 환경 값, filesystem 접근을 추가하지 않는다.
- [x] UI component 내부에 별도 상태머신이나 boolean flag를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] overlay query는 presenter output에서 명시적으로 전달한다.
- [x] 런타임 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] overlay 자체 상태 전이는 Task 012 lifecycle을 사용한다.
- [x] Escape key는 기존 `onSearchEscape` boundary를 통해 lifecycle close 흐름으로 전달된다.
- [x] Tab loop는 modal keyboard policy에서 처리한다.
- [x] 새 상태나 flag를 추가하지 않는다.

## 9. TDD Plan

- [x] Navigator source test에 `handleModalKeyboard` 사용과 직접 Tab focus 구현 금지 검증을 먼저 추가한다.
- [x] 실패 테스트를 확인한다.
- [x] `react_document_navigator.ts`에 최소 구현을 추가한다.
- [x] Navigator render tests와 modal keyboard policy tests를 함께 실행한다.

## 10. Implementation Checklist

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] `react_document_navigator.ts`에서 `handleModalKeyboard`를 import한다.
- [x] overlay dialog `onKeyDown`에서 공통 policy를 호출한다.
- [x] Escape dismiss callback이 `overlay.query`를 유지하는지 확인한다.
- [x] component 내부 직접 Tab focus loop를 추가하지 않는다.
- [x] 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책을 위반하는 새 로그가 없다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름은 기존 modal keyboard policy와 overlay lifecycle에 위임된다.
- [x] 리팩터링과 기능 변경을 작게 유지했다.

## 12. Completion Report

- [x] 수행한 변경 사항: global search overlay dialog에 `handleModalKeyboard`를 연결하고 source contract test를 추가했다.
- [x] 생성하거나 수정한 파일: `.tasks/task014.md`, `.tasks/task015.md`, `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/tests/desktop_react_navigator_render_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_react_navigator_render_tests.ts apps/desktop/tests/modal_keyboard_policy_tests.ts` 통과.
- [x] 검증한 항목: shared keyboard policy import, overlay `onKeyDown`, Escape callback query 보존, 직접 Tab loop 미작성.
- [x] 남은 위험 요소: initial focus와 result open 후 focus restoration target은 아직 별도 계약으로 검증되지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용: packaged/browser smoke에서 실제 keyboard flow를 확인할 수 있는 visual/DOM evidence를 보강한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task016.md`로 결정한다.
- [x] 다음 태스크를 `task016.md`로 생성한다.
- [x] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
