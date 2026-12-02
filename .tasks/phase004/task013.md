# Task 013. 전역 검색 Overlay Lifecycle Runtime Wiring

## 1. Task Purpose

- [x] 전역 검색 overlay의 상태머신을 desktop entry의 실제 open, search result reconciliation, escape close, result open 흐름에 연결한다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point` 중 overlay lifecycle과 result opening, return context를 runtime 동작으로 묶는 목표에 기여한다.
- [x] 완료 후 검색 overlay는 ad hoc boolean flag 없이 명시적 lifecycle transition 결과를 기준으로 route side effect와 동기화된다.

## 2. Current Context

- [x] Task 010에서 검색 결과 화면을 bounded dialog panel로 정리했다.
- [x] Task 011에서 overlay presentation mapping을 presenter로 분리했다.
- [x] Task 012에서 `Closed`, `Open`, `Searching`, `ResultsReady`, `Empty`, `Failed` 상태머신과 transition function을 만들었다.
- [x] 이번 태스크 시작 전 상태머신은 desktop entry runtime에 연결되지 않았다.

## 3. Scope

### Included

- [x] `desktop_entry.ts`에 global search overlay lifecycle state/ref를 추가한다.
- [x] `openNavigator`, navigator result reconciliation, `closeSearchWithEscape`, search result document open 흐름에서 transition을 호출한다.
- [x] desktop entry route integration test에 lifecycle wiring source contract를 추가한다.

### Excluded

- [x] asset 검색 결과 opening은 현재 document navigator 결과 모델 범위 밖이므로 후속 태스크로 넘긴다.
- [x] focus trap과 overlay DOM focus restoration 구현은 후속 interaction task로 넘긴다.
- [x] Search route 제거의 최종 라우터 정리는 이번 태스크에서 수행하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] desktop entry가 `createGlobalSearchOverlayLifecycle`로 overlay lifecycle state를 초기화한다.
- [x] 입력은 앱 bootstrap 시점의 빈 상태다.
- [x] 출력은 `Closed` lifecycle state와 ref 동기화다.
- [x] 실패 조건은 lifecycle helper를 import하지 않거나 local boolean flag로 상태를 대체하는 경우다.

### Functional Unit 2

- [x] 검색 시작과 검색 결과 resolution을 lifecycle transition으로 기록한다.
- [x] 입력은 검색 query, 현재 route, navigator display state, result count다.
- [x] 출력은 `OpenRequested`, `SearchSucceeded`, `SearchFailed` transition 결과다.
- [x] 실패 조건은 navigator result가 들어와도 overlay state가 `Searching`에서 완료 상태로 전이되지 않는 경우다.

### Functional Unit 3

- [x] Escape 닫기와 결과 문서 열기를 lifecycle transition으로 기록한다.
- [x] 입력은 Escape event query, origin route, document result id다.
- [x] 출력은 `Closed` state와 기존 search return context 유지다.
- [x] 실패 조건은 결과를 열 때 검색 return context가 깨지거나 내부 document id가 UI에 새로 노출되는 경우다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop adapter/orchestration 계층이다.
- [x] lifecycle state machine은 순수 module이며 React component와 DOM 접근을 포함하지 않는다.
- [x] `desktop_entry.ts`는 transition result를 받아 route와 UI state를 조정하는 composition boundary 역할만 수행한다.
- [x] 도메인, 유스케이스, 인프라 파일은 변경하지 않는다.
- [x] 외부 시스템 접근, 환경 값 조회, filesystem 접근을 추가하지 않는다.
- [x] 전역 mutable state 대신 React state와 ref를 사용해 현재 lifecycle state를 명시적으로 전달한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] lifecycle transition에 필요한 값은 `query`, `originRoute`, `resultCount`, `documentId` 인자로 전달한다.
- [x] 프로세스 중간 설정 삽입 또는 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이번 태스크는 Product Log를 추가하지 않는다.
- [x] 검색 완료/실패 Product Log는 실제 logging boundary가 정리되는 후속 태스크에서 transition result를 기준으로 추가한다.

### Field Debug Log

- [x] 이번 태스크는 Field Debug Log를 추가하지 않는다.
- [x] 후속 디버그 로그가 필요하면 query 원문 대신 hash/count/status만 허용한다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 검증은 로그가 아니라 source contract와 unit test로 수행한다.

## 8. State Machine Requirements

- [x] `OpenRequested`는 `openNavigator`에서 호출한다.
- [x] `SearchSucceeded`는 navigator model이 `Ready` 또는 `EmptyResult`가 되었을 때 호출한다.
- [x] `SearchFailed`는 navigator model이 `Failed`가 되었을 때 호출한다.
- [x] `EscapePressed`는 `closeSearchWithEscape`에서 호출한다.
- [x] `ResultOpened`는 search result에서 document route로 전환될 때 호출한다.
- [x] 상태 전이는 `globalSearchOverlayRef.current`와 React state에 같이 반영한다.

## 9. TDD Plan

- [x] 실패하는 desktop entry route integration test를 먼저 작성한다.
- [x] lifecycle import, state/ref, `OpenRequested`, `SearchSucceeded`, `EscapePressed`, `ResultOpened` wiring token을 검증한다.
- [x] local boolean search-open flag가 없음을 검증한다.
- [x] 최소 구현으로 테스트를 통과시킨다.
- [x] lifecycle unit test와 desktop entry source contract를 함께 실행한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `desktop_entry.ts`에 lifecycle import를 추가한다.
- [x] lifecycle React state와 ref를 추가한다.
- [x] 검색 시작, 완료, 실패, 닫기, 결과 열기 transition을 wiring한다.
- [x] 계층 간 의존성이 adapter/orchestration 범위에 머무는지 확인한다.
- [x] 환경 값, filesystem, network 접근을 추가하지 않았는지 확인한다.
- [x] 새 로그가 없는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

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
- [x] 검색 overlay 흐름이 flag 조합이 아니라 명시적 상태 전이로 표현되었다.
- [x] 리팩터링과 기능 변경을 작게 유지했다.

## 12. Completion Report

- [x] 수행한 변경 사항: desktop entry의 global search open/result/failure/escape/result-open 흐름을 `transitionGlobalSearchOverlay`로 연결했다.
- [x] 생성하거나 수정한 파일: `.tasks/task012.md`, `.tasks/task013.md`, `apps/desktop/src/desktop_entry.ts`, `apps/desktop/tests/desktop_entry_route_integration_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/global_search_overlay_lifecycle_tests.ts` 통과.
- [x] 검증한 항목: lifecycle import/state/ref, open/success/failure/escape/result-open transition wiring, local boolean flag 미사용.
- [x] 남은 위험 요소: `Cmd+K`는 아직 overlay open이 아니라 topbar search input focus만 수행한다.
- [x] 후속 태스크에서 이어받아야 할 내용: `Cmd+K`와 topbar focus가 overlay open/focus policy와 같은 lifecycle event를 사용하도록 연결한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task014.md`로 결정한다.
- [x] 다음 태스크를 `task014.md`로 생성한다.
- [x] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
