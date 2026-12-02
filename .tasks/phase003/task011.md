# Task 011. 검색 Escape 단계 닫기와 원래 Route 복원

## 1. Task Purpose
- [x] Search에서 Escape를 단계적으로 처리하고 검색 시작 전 메뉴 맥락을 복원한다.
- [x] `SEARCH-010`, `NAV-006`, Phase 1 완료 기준에 기여한다.
- [x] 첫 Escape는 query/result를 비우고 두 번째 Escape는 원래 route와 selection으로 돌아간다.

## 2. Current Context
- [x] Enter submit과 Command+K focus는 구현됐지만 Escape 계약은 없다.
- [x] Search route selection에는 origin kind만 있어 Canvas ID 등 전체 복귀 target은 별도 명시적 context가 필요하다.
- [x] 복귀 context에는 route가 허용한 사용자 맥락 identity만 저장하고 path/version identity는 저장하지 않는다.

## 3. Scope
### Included
- [x] query 유무에 따른 `ClearQuery | ReturnToOrigin` 순수 intent를 구현한다.
- [x] 공통 search input의 Escape keyboard adapter를 연결한다.
- [x] entry가 Search 시작 전 route/selection을 보존하고 두 번째 Escape에 복원한다.
### Excluded
- [x] 브라우저 history API와 영구 저장은 제외한다.
- [x] 다른 일반 input의 Escape 동작은 변경하지 않는다.
- [x] dirty guard 우회는 허용하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] non-empty query는 ClearQuery, empty query는 ReturnToOrigin intent를 반환한다.
- [x] origin이 없거나 Search이면 Home fallback을 사용한다.
### Functional Unit 2
- [x] search input Escape가 submit을 발생시키지 않고 명시적 callback을 호출한다.
- [x] 첫 Escape는 input을 비우고 검색 generation을 갱신한다.
### Functional Unit 3
- [x] Search 진입 성공 후에만 origin route/selection을 보존한다.
- [x] 두 번째 Escape는 `requestDesktopRoute`를 사용해 dirty guard와 route validation을 유지한다.

## 5. Architecture Notes
- [x] intent는 React/DOM/native I/O에 의존하지 않는다.
- [x] keyboard 처리는 shared shell adapter, route 복귀는 composition에 둔다.
- [x] Domain/Usecase/Port는 변경하지 않는다.

## 6. Configuration Rules
- [x] 외부 설정과 환경 조회를 추가하지 않는다.
- [x] origin은 component state로 명시적으로 전달한다.
- [x] 전역 mutable state를 사용하지 않는다.

## 7. Logging Requirements
- [x] Product/Field/Development 로그를 추가하지 않고 query 원문을 기록하지 않는다.

## 8. State Machine Requirements
- [x] `ClearQuery | ReturnToOrigin` intent를 query 상태로 결정한다.
- [x] 복귀 실패 시 현재 Search route를 유지한다.
- [x] boolean flag 조합을 추가하지 않는다.

## 9. TDD Plan
- [x] intent, keyboard callback, origin route integration RED를 먼저 작성한다.
- [x] 최소 구현 후 focused/전체 desktop test와 asset build를 실행한다.

## 10. Implementation Checklist
- [x] RED를 확인했다. intent, shell callback과 entry origin 조립 부재가 실패했다.
- [x] intent와 keyboard adapter를 구현한다.
- [x] origin context와 entry action을 연결한다.
- [x] 전체 회귀를 검증한다.

## 11. Validation Checklist
- [x] 첫 Escape는 Search에 남아 query/result를 비운다.
- [x] 두 번째 Escape는 검색 전 route/selection으로 복귀한다.
- [x] query 원문과 내부 identity를 UI/log에 새로 노출하지 않는다.
- [x] 기존 Enter와 Command+K가 유지된다.

## 12. Completion Report
- [x] `desktop_search_escape_intent.ts`, shared shell keyboard adapter, navigator callback과 entry origin context를 추가했다.
- [x] focused 24/24, 전체 desktop 467/467, asset build와 diff check를 통과했다. 이후 대조에서 `SEARCH-006` snippet 손실이 발견되어 Phase 1 완료 판정은 재개했다.

## 13. Next Task Decision Hook
- [x] Phase 1 완료 후 Phase 2 Home/Document 진입 구현을 비교한다.
- [x] 다음 태스크는 실제 코드 차이를 기준으로 생성한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] 사용자 결정이나 외부 권한이 필요하다.
