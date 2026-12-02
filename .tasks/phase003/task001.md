# Task 001. 통합 UI 액션 인벤토리와 메뉴 정체성 기준선

## 1. Task Purpose

- [x] Phase 0의 첫 작업으로 모든 React 화면에 표시되는 액션과 core/exploration manifest를 하나의 검증 경계에서 대조한다.
- [x] `.tasks/plan.md`의 `NAV-001`~`NAV-010`, Phase 0 action inventory와 requirement-evidence 준비에 기여한다.
- [x] 완료 후 새 visible action의 미분류, 충돌 계약, Search의 주 메뉴 오인과 active menu 중복을 자동 검출할 수 있어야 한다.

## 2. Current Context

- [x] core와 exploration manifest 및 개별 테스트는 존재하지만 전체 화면을 합친 양방향 inventory는 없다.
- [x] 이전 활성 태스크는 없으며 보관된 phase 결과는 구현 기준선으로만 사용한다.
- [x] Phase 0 exit gate 전에 현재 source에서 action 누락과 메뉴 정체성을 다시 증명해야 한다.
- [x] `.tasks`는 로컬 작업 기록이며 Git에서 의도적으로 제외된다. 현재 작업 트리의 사용자 변경은 되돌리지 않는다.

## 3. Scope

### Included

- [x] core/exploration 계약을 통합하는 중립적 UI action catalog를 추가한다.
- [x] 모든 `react_*.ts` 화면의 literal `data-action`을 추출해 미분류와 중복 충돌을 판정한다.
- [x] Home, Document, Graph, Canvas, Assets, Backup의 active menu 1개와 Search의 active menu 0개 계약을 검증한다.

### Excluded

- [x] 개별 버튼의 native command 구현과 durability를 변경하지 않는다.
- [x] CSS, 화면 배치, 사용자 문구를 변경하지 않는다.
- [x] 동적 template action의 전체 상태별 렌더 검증과 packaged screenshot은 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 입력은 core/exploration `UiActionContract` 목록이고 출력은 action ID 기준 통합 catalog 또는 안정적 충돌 issue다.
- [x] 동일 ID의 계약이 boundary/target/durability에서 호환되면 하나의 catalog 항목으로 정규화한다.
- [x] 같은 ID가 서로 다른 실행 의미를 가지면 `ACTION_CONTRACT_CONFLICT`로 실패한다.
- [x] hidden out-of-scope 액션이 visible connected 계약과 병합되면 실패한다.

### Functional Unit 2

- [x] 입력은 현재 React 화면 source 목록이고 출력은 literal action ID와 source 위치의 inventory다.
- [x] 모든 literal action이 통합 catalog에 있으면 성공한다.
- [x] 미분류 action과 빈 action ID는 실패하며 always-visible 계약 검증은 기존 render validator가 담당한다.
- [x] template literal과 callback 연결은 이 기능이 성공으로 추정하지 않고 별도 render evidence 대상으로 남긴다.

### Functional Unit 3

- [x] 입력은 각 route의 `WorkspaceShellModel`이고 출력은 navigation route/active count다.
- [x] 여섯 주 메뉴 route에서는 active가 정확히 하나이며 Search route에서는 active가 0개여야 한다.
- [x] Search가 navigation 배열에 포함되거나 주 메뉴 순서가 달라지면 실패한다.

## 5. Architecture Notes

- [x] 변경 계층은 test/release adapter와 presentation contract로 제한한다.
- [x] Domain과 Usecase는 변경하지 않는다. UI source read는 테스트 경계에서만 수행한다.
- [x] 의존 방향은 test adapter -> presentation contract이며 내부 계층은 test utility에 의존하지 않는다.
- [x] filesystem source read는 Node test adapter에서만 수행한다.
- [x] 통합 함수는 filesystem을 받지 않고 명시적 contract 배열을 입력받는 순수 함수로 구현한다.
- [x] 전역 상태, 숨겨진 I/O와 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일과 새 환경 값은 추가하지 않는다.
- [x] 환경 값 수신은 이 태스크의 변경 대상이 아니다.
- [x] 전역 설정 상수를 추가하지 않는다.
- [x] source 목록은 테스트 입력으로 명시한다.
- [x] 프로세스 중간 환경 설정 삽입·변경을 수행하지 않는다.
- [x] runtime config 조회를 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 제품 동작을 바꾸지 않으므로 Product Log를 추가하지 않는다.
- [x] 사용자 데이터와 내부 source path를 제품 로그에 기록하지 않는다.
- [x] 검증 실패는 테스트 assertion으로만 보고한다.

### Field Debug Log

- [x] 현장 디버그 로그가 필요하지 않다.
- [x] 활성화 조건을 추가하지 않는다.
- [x] 사용자 원문 마스킹 대상이 생기지 않는다.
- [x] 보존 로그를 생성하지 않는다.

### Development Log

- [x] 테스트 실패에 action ID와 안정적 issue code만 표시한다.
- [x] production 코드 경로에서 출력하지 않는다.
- [x] 임시 console 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 이번 태스크는 정적 계약 검증이므로 새 상태머신이 필요하지 않다.
- [x] route 상태를 boolean 조합으로 추가하지 않는다.
- [x] 별도 상태 목록이 없다.
- [x] 별도 이벤트 목록이 없다.
- [x] shell active 판정은 기존 순수 model contract를 사용한다.
- [x] 실패는 안정적 issue code 또는 assertion으로 종료한다.
- [x] 검증 함수는 동일 입력에 결정적인 결과를 반환한다.

## 9. TDD Plan

- [x] 통합 catalog 충돌과 미분류 literal action을 실패시키는 테스트를 먼저 작성한다.
- [x] 테스트 대상은 통합 action catalog 순수 함수와 source inventory adapter다.
- [x] 호환 계약 병합과 현재 화면 전체 분류 성공을 테스트한다.
- [x] boundary/target 충돌, unclassified action과 Search navigation 혼입 실패를 테스트한다.
- [x] 빈 action과 호환·비호환 중복 계약 경계를 테스트한다.
- [x] filesystem은 source 문자열 fixture로 대체 가능하게 하고 실제 파일 read는 통합 테스트에만 둔다.
- [x] 설정 전달 변경이 없음을 source import 경계로 검증한다.
- [x] 로그 추가 없음과 issue payload 비민감성을 확인한다.
- [x] 새 상태 전이는 없다.
- [x] 테스트를 통과하는 최소 catalog 구현만 작성한다.
- [x] 통과 후 함수와 issue 이름을 안정적인 계약으로 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] presentation/test 경계 의존성을 확인한다.
- [x] filesystem 접근이 test adapter에만 있는지 확인한다.
- [x] 설정 값 접근이 추가되지 않았는지 확인한다.
- [x] 제품 로그가 추가되지 않았는지 확인한다.
- [x] 새 상태 관리가 필요하지 않음을 기록했다.
- [x] 중복과 구조 문제를 정리한다.
- [x] focused 및 영향 범위 테스트를 실행한다.

## 11. Validation Checklist

- [x] 세 기능 요구사항이 충족되었다.
- [x] focused와 관련 shell/manifest 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] Domain 계층은 변경되지 않는다.
- [x] 새 Usecase가 없으며 presentation contract 입력/출력이 명시적이다.
- [x] 외부 환경 값을 조회하지 않는다.
- [x] 전역 설정을 추가하지 않는다.
- [x] 로그 등급 정책을 위반하지 않는다.
- [x] Development Log가 production에 추가되지 않는다.
- [x] 복잡한 flag 흐름을 추가하지 않는다.
- [x] 기능 변경과 구조 정리가 분리되었다.

## 12. Completion Report

- [x] 통합 action catalog, literal source inventory와 충돌/미분류 issue를 구현하고 누락된 문서 diff·restore·empty-state 액션 10종을 manifest에 분류했다.
- [x] `apps/desktop/src/ui_action_inventory.ts`, `apps/desktop/tests/ui_action_inventory_tests.ts`, `apps/desktop/src/core_ui_action_manifest.ts`를 생성 또는 수정했다.
- [x] RED: 신규 focused test가 `ERR_MODULE_NOT_FOUND`로 실패했고, 최소 구현 뒤 실제 미분류 11개 occurrence를 검출했다. GREEN: focused 21/21, 원격 smoke와 독립 benchmark를 제외한 desktop TypeScript 410/410이 통과했다.
- [x] 모든 `react_*.ts` literal action과 Home/Search/Document/Graph/Canvas/Assets/Backup route active-menu 계약을 검증했다.
- [x] template literal action의 가능한 값, 실제 callback 연결과 packaged screenshot/action evidence는 정적 literal inventory만으로 완료되지 않는다.
- [x] 다음 우선순위는 Phase 0의 동적 액션 값과 실제 렌더 callback/disabled-reason 양방향 검증이다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표는 아직 달성되지 않았음을 확인한다.
- [ ] 도달했다면 추가 태스크를 만들지 않는다.
- [x] Phase 0의 남은 baseline은 동적 action, callback 연결, disabled reason과 실제 route render evidence다.
- [x] 가장 높은 우선순위로 보이는 액션이 실제 callback에 연결되는지 검증하는 작업을 선택했다.
- [x] 다음 범위를 동적 action expansion, render observation, callback/disabled 판정의 세 기능으로 제한한다.
- [x] 테스트와 실제 route fixture 검증을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않음을 확인한다.
- [x] 다음 번호를 `task002.md`로 결정한다.
- [ ] `.tasks/task002.md`를 생성한다.
- [ ] 생성 직후 실행한다.

## 14. Stop Conditions

- [ ] 계획의 최종 목표에 도달했다.
- [ ] 요구사항이 불명확해 안전한 구현이 불가능하다.
- [ ] 필수 외부 권한이나 비밀값이 없다.
- [ ] `AGENTS.md`와 충돌하는 요구가 발견되었다.
- [ ] 테스트 환경이 없어 완료를 판단할 수 없다.
- [ ] 코드 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 제품 선택지가 발생했다.
