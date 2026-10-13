# Task 002. 동적 UI 액션과 실제 Shell 콜백 연결 검증

## 1. Task Purpose

- [x] template literal로 생성되는 UI action family와 실제 shell callback 연결을 Phase 0 증거에 포함한다.
- [x] `.tasks/plan.md` Phase 0의 visible action -> callback -> boundary 양방향 검증과 `NAV-001`~`NAV-010`에 기여한다.
- [x] 완료 후 동적 action 값 누락과 form-bound 검색 입력의 오판을 자동 검출해야 한다.

## 2. Current Context

- [x] task001에서 literal action 통합 catalog와 주 메뉴 active 계약을 완료하고 desktop TypeScript 410개를 통과했다.
- [x] literal scanner는 template action과 ternary/variable action을 성공으로 추정하지 않는다.
- [x] 공통 shell 검색 input은 form submit으로 처리되지만 기존 collector는 input 자체 callback만 검사한다.
- [x] 현재 범위는 macOS 개인 로컬 앱이며 remote smoke는 release gate 대상이 아니다.

## 3. Scope

### Included

- [x] 현재 source의 template `data-action` 표현과 허용 action ID family를 명시적으로 연결한다.
- [x] form submit에 연결된 named input을 ancestor submit callback과 함께 관찰한다.
- [x] 모든 shell route의 실제 rendered control을 통합 catalog로 검증한다.

### Excluded

- [x] document/Graph/Canvas의 모든 상태 fixture 렌더는 후속 태스크로 넘긴다.
- [x] native command와 durable readback 구현을 변경하지 않는다.
- [x] UI 레이아웃과 문구를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 입력은 source template occurrence, family declaration과 통합 catalog다.
- [x] 모든 occurrence가 하나의 family를 가지고 모든 확장 ID가 catalog에 있으면 성공한다.
- [x] family 누락, stale declaration, 빈 확장 또는 미분류 확장은 안정적 issue로 실패한다.
- [x] expression을 실행하거나 임의 문자열을 생성하지 않는다.

### Functional Unit 2

- [x] 입력은 React host tree이고 출력은 action ID, enabled, callbackConnected observation이다.
- [x] named form input은 ancestor form의 submit callback이 있으면 연결된 것으로 판정한다.
- [x] submit callback이나 name이 없으면 연결되지 않은 것으로 판정한다.
- [x] 일반 input/select/textarea의 기존 직접 callback 규칙은 유지한다.

### Functional Unit 3

- [x] 입력은 일곱 route별 실제 shared shell tree와 통합 catalog다.
- [x] 여섯 주 메뉴 navigation, 전역 검색, 새 문서 action의 callback과 disabled reason을 확인한다.
- [x] Search route는 주 메뉴 active를 만들지 않으면서 검색 form을 유지한다.
- [x] enabled control에 callback이 없거나 hidden action이 렌더되면 실패한다.

## 5. Architecture Notes

- [x] presentation contract와 test adapter만 변경한다.
- [x] Domain/Usecase/Infrastructure는 변경하지 않는다.
- [x] source read는 테스트 경계, action expansion과 React observation은 순수 함수에 둔다.
- [x] 외부 시스템 접근은 추가하지 않는다.
- [x] 동적 family와 observation의 입력/출력을 명시적 immutable DTO로 유지한다.
- [x] 전역 상태와 숨겨진 I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] 새 외부 설정과 환경 값이 없다.
- [x] bootstrap 환경 수신을 변경하지 않는다.
- [x] 전역 config를 추가하지 않는다.
- [x] family declaration은 제품 설정이 아닌 compile-time 검증 계약이다.
- [x] 프로세스 중간 설정을 변경하지 않는다.
- [x] runtime 환경 재조회를 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] action ID 검증을 제품 운영 로그에 기록하지 않는다.
- [x] 사용자 원문을 다루지 않는다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다.
- [x] 활성화 조건을 추가하지 않는다.
- [x] 마스킹 대상 데이터가 없다.
- [x] 보존 결과를 만들지 않는다.

### Development Log

- [x] issue code와 action ID는 테스트 assertion에서만 사용한다.
- [x] production 기본 동작에 출력하지 않는다.
- [x] 임시 console 출력은 추가하지 않는다.

## 8. State Machine Requirements

- [x] 정적 family와 render observation이므로 새 상태머신은 필요하지 않다.
- [x] route 상태 boolean을 추가하지 않는다.
- [x] 별도 상태 목록이 없다.
- [x] 별도 이벤트 목록이 없다.
- [x] 기존 shell model의 route/active 전이를 재사용한다.
- [x] 실패는 검증 issue로 종료한다.
- [x] 동일 입력에 결정적인 결과를 반환한다.

## 9. TDD Plan

- [x] template family 누락과 form-bound callback 오판 테스트를 먼저 작성한다.
- [x] action inventory와 React collector를 테스트 대상으로 한다.
- [x] 현재 7개 template family와 모든 route shell 성공을 테스트한다.
- [x] missing family, unclassified expansion, submit callback/name 누락을 테스트한다.
- [x] 빈 family와 Search route active count를 경계로 검증한다.
- [x] filesystem은 테스트 adapter에만 둔다.
- [x] 설정 변경이 없음을 확인한다.
- [x] 로그 변경이 없음을 확인한다.
- [x] 새 상태 전이는 없다.
- [x] 최소 구현으로 통과시킨다.
- [x] 기존 collector 규칙을 깨지 않게 정리한다.

## 10. Implementation Checklist

- [x] 테스트를 먼저 작성한다.
- [x] 의도한 RED 실패를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] presentation 경계를 확인한다.
- [x] source filesystem read가 test에만 있는지 확인한다.
- [x] 설정 접근이 추가되지 않았는지 확인한다.
- [x] 로그가 추가되지 않았는지 확인한다.
- [x] 상태머신이 불필요함을 기록했다.
- [x] 중복을 정리한다.
- [x] focused와 전체 영향 테스트를 실행한다.

## 11. Validation Checklist

- [x] 세 기능이 완료되었다.
- [x] 관련 테스트가 모두 통과한다.
- [x] RED 테스트 기록이 있다.
- [x] Domain은 변경되지 않는다.
- [x] 순수 함수 입력/출력이 명시적이다.
- [x] 환경 값을 재조회하지 않는다.
- [x] 전역 설정을 사용하지 않는다.
- [x] 로그 정책을 위반하지 않는다.
- [x] production Development Log가 없다.
- [x] flag 상태를 추가하지 않는다.
- [x] task001 정리와 이번 기능이 분리되었다.

## 12. Completion Report

- [x] template family audit와 form ancestor callback context를 구현하고 실제 shared shell 렌더를 통합 catalog로 검증했다.
- [x] `current_dynamic_ui_action_families.ts`, `ui_action_inventory.ts`, `ui_action_contract.ts`, `ui_action_inventory_tests.ts`를 생성 또는 수정했다.
- [x] RED는 dynamic family 모듈 부재로 실패했다. GREEN은 focused 21/21과 개인 로컬 desktop TypeScript 414/414 통과다.
- [x] navigator, shell, authoring mode/inspector/Graph depth·direction, asset filter의 7개 family와 일곱 route를 검증했다.
- [x] ternary/variable action의 모든 branch와 packaged screenshot/action evidence는 후속 검증으로 남는다.
- [x] 다음 우선순위는 Phase 0가 명시한 검색 benchmark marker/result/error assertion의 fail-closed 보장이다.

## 13. Next Task Decision Hook

- [x] 최종 목표는 아직 달성되지 않았다.
- [ ] 도달 시 추가 태스크를 만들지 않는다.
- [x] Phase 0의 benchmark 신뢰성과 conditional action/package evidence가 남았다.
- [x] 검색 benchmark fail-closed를 다음 최우선 작업으로 선택했다.
- [x] output parse, semantic assertion, process exit의 세 기능으로 제한한다.
- [x] unit test와 실제 benchmark 검증을 포함한다.
- [x] `AGENTS.md`와 충돌하지 않는다.
- [x] 다음 번호는 `task003.md`다.
- [ ] 필요하면 다음 태스크를 생성한다.
- [ ] 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] 계획 최종 목표에 도달했다.
- [ ] 안전하게 결정할 수 없는 요구가 있다.
- [ ] 외부 권한이나 비밀값이 필요하다.
- [ ] `AGENTS.md` 충돌이 있다.
- [ ] 검증 환경이 없다.
- [ ] 코드 구조가 계획과 크게 다르다.
- [ ] 사용자 제품 결정이 필요하다.