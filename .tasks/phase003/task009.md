# Task 009. Route Query Epoch와 Home 지연 응답 차단

## 1. Task Purpose
- [x] 빠른 메뉴 전환 중 이전 route의 늦은 비동기 응답이 현재 화면 상태를 덮지 못하게 한다.
- [x] `plan.md`의 `NAV-010`, Phase 1 route lifecycle 요구사항과 20회 전환 검증에 기여한다.
- [x] 완료 후 Home query는 같은 route의 최신 요청이면서 현재 활성 route일 때만 반영되어야 한다.

## 2. Current Context
- [x] Search, Graph, Canvas, Assets controller에는 generation 비교가 존재한다.
- [x] Home의 `loadHome`은 완료 시 활성 route와 요청 세대를 확인하지 않고 `setHomeModel`을 호출한다.
- [x] route query guard는 UI composition 책임이며 Domain/Usecase와 native port 계약을 변경하지 않는다.

## 3. Scope
### Included
- [x] route 활성화와 query 시작을 단조 증가 epoch로 표현하는 순수 상태 전이를 추가한다.
- [x] Home 초기 load, 재진입 load와 retry completion을 epoch로 검증한다.
- [x] fake delayed completion을 사용한 20회 빠른 route 전환 테스트를 추가한다.
### Excluded
- [x] Graph, Canvas, Assets 내부 generation 구현 교체는 제외한다.
- [x] 실제 native command cancellation과 네트워크 abort는 제외한다.
- [x] route controller의 dirty-document 결정 상태는 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] `RouteActivated`와 query 시작을 순수 transition으로 처리한다.
- [x] query ticket은 route kind와 epoch만 포함하며 query 원문이나 사용자 identity를 포함하지 않는다.
- [x] 오래된 epoch와 비활성 route ticket은 결정적으로 거부한다.
### Functional Unit 2
- [x] Home query 시작 전에 ticket을 발급하고 성공·실패 완료 전에 acceptance를 검사한다.
- [x] 같은 Home route retry가 이전 Home 요청을 무효화한다.
- [x] 다른 route로 이동한 뒤 도착한 Home completion은 state setter를 호출하지 않는다.
### Functional Unit 3
- [x] Home과 Document를 20회 교차 활성화하고 completion을 역순으로 전달한다.
- [x] 마지막 활성 route의 최신 ticket만 accepted인지 검증한다.
- [x] 잘못된 route와 epoch 입력을 거부하는 경계값을 검증한다.

## 5. Architecture Notes
- [x] 순수 lifecycle state는 React, DOM, native client와 logger에 의존하지 않는다.
- [x] `desktop_entry` composition만 lifecycle ref와 Home side effect를 조립한다.
- [x] 기존 Home usecase/client input-output 계약은 유지한다.
- [x] 외부 I/O는 기존 client port 경계에서만 수행한다.

## 6. Configuration Rules
- [x] 새 환경 값과 외부 설정을 추가하지 않는다.
- [x] epoch는 runtime config가 아니라 명시적 in-memory lifecycle state다.
- [x] 전역 singleton이나 runtime 설정 변경을 사용하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] stale discard는 정상 제어 흐름이므로 Product Log를 추가하지 않는다.
### Field Debug Log
- [x] query 원문과 route identity 추적 로그를 추가하지 않는다.
### Development Log
- [x] fake delayed test assertion으로 검증하고 console log를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 상태는 `activeRoute`와 단조 증가 `epoch`로 구성한다.
- [x] route 활성화와 query 시작이 epoch를 증가시킨다.
- [x] completion은 state를 변경하지 않고 ticket acceptance 결과만 반환한다.
- [x] boolean flag 조합을 추가하지 않는다.

## 9. TDD Plan
- [x] stale ticket, same-route retry와 20회 역순 completion 실패 테스트를 먼저 작성한다.
- [x] 순수 transition과 acceptance 최소 구현을 작성한다.
- [x] Home entry integration source test를 먼저 실패시킨 뒤 composition을 연결한다.
- [x] focused test와 전체 desktop test 및 asset build를 실행한다.

## 10. Implementation Checklist
- [x] RED를 확인했다. 모듈 부재와 entry 조립 부재가 각각 실패했다.
- [x] route query lifecycle 순수 모듈을 구현한다.
- [x] Home loading 성공·실패 경로에 ticket acceptance를 적용한다.
- [x] stable route commit에서 lifecycle route를 활성화한다.
- [x] 전체 회귀 검증을 수행한다.

## 11. Validation Checklist
- [x] 20회 빠른 전환에서 stale completion 19개가 현재 state를 변경하지 않는다.
- [x] 같은 route의 이전 query completion도 거부한다.
- [x] 현재 route의 최신 completion은 정상 반영된다.
- [x] query 원문, 내부 ID와 경로를 state/log/UI에 추가하지 않는다.
- [x] Domain/Usecase/Port 의존 방향을 변경하지 않는다.

## 12. Completion Report
- [x] `desktop_route_query_lifecycle.ts`와 테스트를 추가하고 `desktop_entry.ts`의 Home 초기/재진입/retry query에 ticket guard를 연결했다.
- [x] focused 13/13, 전체 desktop 458/458와 asset build를 통과했다.
- [x] Phase 1에는 검색 loading/empty/failure의 명시적 상태 전이와 bounded pagination이 남았다.

## 13. Next Task Decision Hook
- [x] Home 경로의 `NAV-010` acceptance를 충족했지만 Phase 1 전체는 미완료다.
- [x] 다음 미충족 목표로 Search 명시적 상태와 bounded result pagination을 선택했다.
- [x] 다음 태스크를 search presentation machine, bounded window, UI controls의 3개 기능으로 제한한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] 사용자 결정 또는 외부 권한이 필요하다.
- [ ] 현재 테스트 환경에서 검증할 수 없다.
