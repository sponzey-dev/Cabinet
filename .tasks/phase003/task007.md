# Task 007. 전역 검색 진입 의도와 포커스 계약

## 1. Task Purpose

- [x] 전역 검색의 submit 의도와 keyboard focus 의도를 분리한다.
- [x] `plan.md` Phase 1의 `NAV-006`, `NAV-008`, `SEARCH-001`, `SEARCH-002`, `SEARCH-010`에 기여한다.
- [x] 완료 후 빈 query는 route/native query를 시작하지 않고 `Command+K`는 공통 topbar search input으로 포커스를 이동해야 한다.

## 2. Current Context

- [x] Task 006으로 Phase 0 actual visual evidence를 완료했다.
- [x] 현재 `openNavigator()`는 빈 query도 Search route와 navigator query를 시작한다.
- [x] 현재 `Command+K`는 search input focus가 아니라 빈 Search route 진입을 호출한다.
- [x] Search 결과 return context와 scroll 복원은 후속 태스크 범위다.

## 3. Scope

### Included

- [x] raw query를 trim하고 `NoOp | Navigate`로 변환하는 순수 search navigation intent를 추가한다.
- [x] 빈 query submit이 route transition과 native search를 시작하지 않도록 desktop composition에 연결한다.
- [x] macOS search shortcut이 현재 shared-shell search input에 focus하도록 연결한다.

### Excluded

- [x] Search 결과 pagination과 result return context는 제외한다.
- [x] search index/domain 구현은 변경하지 않는다.
- [x] debounce 정책과 성능 benchmark는 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 입력은 raw query, workspace identity와 현재 route kind다.
- [x] 공백 제거 후 비어 있으면 `NoOp(EmptyQuery)`를 반환한다.
- [x] 유효 query면 명시적 Search route query와 origin selection을 반환한다.
- [x] workspace가 비어 있으면 stable invalid-input error로 실패한다.

### Functional Unit 2

- [x] shared shell의 `workspace-search-input`을 찾아 focus하는 adapter helper를 제공한다.
- [x] 입력이 없거나 focus할 수 없으면 false를 반환하고 숨겨진 fallback I/O를 수행하지 않는다.
- [x] 성공 시 focus를 이동하고 true를 반환한다.

### Functional Unit 3

- [x] desktop composition의 form submit과 `Command+K`를 서로 다른 helper에 연결한다.
- [x] submit 성공 때만 generation을 증가시키고 navigator query를 시작한다.
- [x] shortcut은 route state와 검색 generation을 변경하지 않는다.

## 5. Architecture Notes

- [x] 순수 intent는 adapter/framework 타입에 의존하지 않는다.
- [x] DOM focus는 desktop UI adapter helper에 격리한다.
- [x] native search는 기존 client port를 유지한다.
- [x] route controller에 query 실행 로직을 넣지 않는다.
- [x] 환경 변수, 전역 mutable state와 숨겨진 I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정은 추가하지 않는다.
- [x] runtime 환경 값을 읽거나 변경하지 않는다.
- [x] workspace와 origin route는 명시적 인자로 전달한다.
- [x] 후속 limit/debounce는 bootstrap policy 전까지 component 상수로 새로 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크에서 새 Product Log를 추가하지 않는다.
- [x] query 원문을 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] 테스트 assertion만 사용하고 production development log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 복잡한 제품 상태머신은 없다.
- [x] search intent는 `NoOp | Navigate` discriminated union으로 표현한다.
- [x] 빈 query를 boolean 부수 효과로 처리하지 않는다.
- [x] 기존 navigator generation guard를 유지한다.

## 9. TDD Plan

- [x] 빈 query, trim query, invalid workspace RED test를 먼저 작성한다.
- [x] focus 성공/대상 없음 RED test를 먼저 작성한다.
- [x] 최소 intent/focus helper를 구현한다.
- [x] desktop entry source integration contract를 추가한다.
- [x] 관련 tests와 전체 desktop tests를 실행한다.

## 10. Implementation Checklist

- [x] 테스트를 먼저 작성하고 모듈 부재 RED를 확인했다.
- [x] 순수 search intent를 구현한다.
- [x] focus adapter를 구현한다.
- [x] desktop composition을 연결한다.
- [x] route/native 호출이 빈 query에서 발생하지 않는지 확인한다.
- [x] shortcut이 route state를 변경하지 않는지 확인한다.
- [x] 관련 테스트, 전체 desktop 449/449와 asset build를 실행했다.

## 11. Validation Checklist

- [x] 유효 query만 Search route와 query model에 전달된다.
- [x] 빈 query는 현재 route를 유지한다.
- [x] `Command+K`가 enabled shared search input에 focus한다.
- [x] Domain/Usecase는 변경되지 않는다.
- [x] 외부 환경 조회와 전역 설정이 없다.
- [x] query 원문 로그가 없다.
- [x] 변경은 독립적으로 리뷰 가능하다.

## 12. Completion Report

- [x] 수행 변경: 검색 submit을 명시적 `NoOp | Navigate` intent로 만들고 shortcut을 focus-only로 변경했다.
- [x] 파일: `desktop_search_navigation.ts`와 test를 추가하고 desktop entry/route integration/shortcut tests를 수정했다.
- [x] RED는 `ERR_MODULE_NOT_FOUND`, GREEN은 focused 13/13, 전체 desktop 449/449다.
- [x] 남은 위험: Search result에서 문서를 연 뒤 query, 선택 위치와 scroll을 복원하는 context는 아직 없다.

## 13. Next Task Decision Hook

- [x] Phase 1 최종 목표는 미도달이다.
- [x] Search result return context와 scroll/selection 복원을 다음 우선순위로 결정했다.
- [x] 다음 태스크를 기능 2~3개로 제한한다.
- [x] 테스트와 검증을 포함한다.
- [x] `AGENTS.md`와 충돌하지 않는다.

## 14. Stop Conditions

- [ ] Phase 1과 plan 최종 목표에 도달했다.
- [ ] 필수 요구가 불명확하다.
- [ ] 외부 권한이나 비밀값이 필요하다.
- [ ] 테스트 환경으로 완료를 검증할 수 없다.
- [ ] 사용자 아키텍처 결정이 필요하다.
