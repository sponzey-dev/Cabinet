# Task 001. Penpot 20260721 Design Contract Baseline

## 1. Task Purpose

- [x] Penpot `20260721` 페이지를 이번 phase의 변경 불가능한 디자인 기준으로 코드와 테스트에서 참조할 수 있게 만든다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 1 `Penpot Design Contract and Baseline Extraction`에 기여한다.
- [x] 완료 후 프로젝트에는 production runtime이 Penpot API에 의존하지 않는 정적 design contract와 검증 테스트가 존재해야 한다.

## 2. Current Context

- [x] `.tasks/plan.md`는 Penpot `20260721` 디자인을 실제 macOS 개인용 로컬 데스크톱 앱에 그대로 적용하는 것을 목표로 한다.
- [x] 기존 React shell과 화면 구현은 `react_workspace_shell.ts`, `react_workspace_home.ts`, `react_document_authoring_workbench.ts`, `react_exploration_surfaces.ts`, `react_backup_recovery.ts`에 분산되어 있다.
- [x] 현재 shell 계약은 Search를 global tool route로 유지하면서 sidebar navigation에서는 제외하는 방향이 일부 반영되어 있다.
- [x] `data-design-reference="penpot-20260713"`가 여전히 일부 UI 출력과 테스트에 남아 있어 후속 task에서 `20260721`로 전환해야 한다.
- [x] 현재 확인된 제약은 `.tasks`가 git 추적 대상이 아니며, 이 태스크의 작업 기록은 로컬 작업 관리용 문서로 유지된다는 점이다.

## 3. Scope

### Included

- [x] Penpot `20260721`의 9개 board id, board name, route/surface mapping을 정적 design contract로 정의한다.
- [x] Penpot `20260721`의 palette, typography, shell route order, forbidden exposure pattern, visual acceptance rule을 정적 contract로 정의한다.
- [x] design contract가 누락, 중복, route mismatch, forbidden exposure 누락 없이 구성되었는지 검증하는 테스트를 작성한다.

### Excluded

- [x] 실제 shell UI를 `data-design-reference="penpot-20260721"`로 변경하지 않는다.
- [x] sidebar Search 제거, global search overlay 구현, route별 visual 적용은 후속 task로 넘긴다.
- [x] Penpot export PNG 저장과 app screenshot 비교 도구 구현은 후속 visual evidence task로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: Penpot `20260721` board inventory를 정적 계약으로 제공한다.
- [x] 입력: 없음. contract module import만 수행한다.
- [x] 출력: board id, board name, surface, route kind, board role, required route 여부.
- [x] 성공 조건: 9개 board가 정확한 id와 이름으로 존재하고 board name이 중복되지 않는다.
- [x] 실패 조건: board 누락, id 중복, route/surface mapping 누락, page id mismatch.

### Functional Unit 2

- [x] 구현할 기능: design fidelity rule과 forbidden exposure pattern을 테스트 가능한 값으로 제공한다.
- [x] 입력: 없음. contract module import만 수행한다.
- [x] 출력: route order, palette, typography, interaction rule, forbidden user-facing pattern.
- [x] 성공 조건: Search sidebar 금지, first-line title, internal id/path/Git/file name 비노출 규칙이 contract에 포함된다.
- [x] 실패 조건: Search가 primary sidebar route에 포함되거나 forbidden pattern이 누락된다.

### Functional Unit 3

- [x] 구현할 기능: design contract 검증 테스트를 추가한다.
- [x] 입력: design contract module.
- [x] 출력: node test pass/fail.
- [x] 성공 조건: contract 검증 테스트가 통과한다.
- [x] 실패 조건: board count, token, acceptance rule, forbidden pattern 중 하나라도 누락되면 테스트가 실패한다.

## 5. Architecture Notes

- [x] 변경되는 계층은 desktop UI contract/test 계층이다.
- [x] 도메인, 유스케이스, 인프라 계층은 변경하지 않는다.
- [x] Penpot API 접근은 production runtime에 추가하지 않는다.
- [x] 정적 contract는 React component가 아니라 test와 후속 UI model 검증에서 사용하는 개발 기준이다.
- [x] 외부 시스템 접근은 없다. Penpot page id와 board id는 코드에 고정된 design reference metadata다.
- [x] 전역 mutable state, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값은 사용하지 않는다.
- [x] Penpot page id는 runtime config가 아니라 design reference constant로만 둔다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않는다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크는 Product Log를 추가하지 않는다.
- [x] 사용자 영향 상태 변화가 없으므로 운영 로그가 필요 없다.
- [x] 민감 정보와 내부 상태 dump를 기록하지 않는다.

### Field Debug Log

- [x] 이 태스크는 Field Debug Log를 추가하지 않는다.
- [x] 현장 활성화 조건이 필요한 기능을 만들지 않는다.
- [x] 민감 정보 마스킹 대상 로그가 없다.

### Development Log

- [x] 이 태스크는 Development Log를 추가하지 않는다.
- [x] 테스트 출력은 node test runner의 pass/fail 결과로 제한한다.
- [x] 프로덕션 기본 동작에 포함되는 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 이 태스크에는 runtime 상태머신이 필요 없다.
- [x] 복잡한 내부 흐름을 boolean flag 조합으로 만들지 않는다.
- [x] visual evidence 상태머신은 후속 task에서 `Pending -> Capturing -> Comparing -> Accepted | Rejected`로 구현한다.
- [x] 상태 전이 테스트는 후속 visual evidence task로 넘긴다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] 테스트 대상은 Penpot design contract module이다.
- [x] 정상 케이스는 9개 board, route order, palette, forbidden pattern 완비를 검증한다.
- [x] 실패 케이스는 validation helper가 board count/page id mismatch를 거부하는 방식으로 검증한다.
- [x] 경계값 테스트는 board array 중복/누락을 validation helper로 검증한다.
- [x] 외부 의존성은 없다.
- [x] 설정 값 전달 방식 테스트는 환경 값을 사용하지 않는 source audit로 대체한다.
- [x] 로그 정책 검증은 Product/Field/Development Log 미추가로 기록한다.
- [x] 상태 전이가 없으므로 상태 전이 테스트는 작성하지 않는다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 필요한 로그를 정책에 맞게 추가한다.
- [x] 상태 관리가 필요한 경우 명시적 상태 전이로 구현한다.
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
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항: Penpot `20260721` 정적 design contract와 검증 테스트를 추가했다.
- [x] 생성하거나 수정한 파일:
  - `apps/desktop/src/penpot_20260721_design_contract.ts`
  - `apps/desktop/tests/penpot_20260721_design_contract_tests.ts`
  - `.tasks/task001.md`
- [x] 실행한 테스트 명령과 결과:
  - `node --test --experimental-strip-types apps/desktop/tests/penpot_20260721_design_contract_tests.ts` 통과
- [x] 검증한 항목:
  - 9개 board id/name/surface mapping
  - primary sidebar route에서 Search 제외
  - forbidden exposure pattern 포함
  - production runtime에 Penpot API 의존 없음
- [x] 남은 위험 요소:
  - 실제 shell root의 `data-design-reference`는 아직 `penpot-20260713`이다.
  - Penpot board PNG export와 app screenshot comparison은 아직 없다.
- [x] 후속 태스크에서 이어받아야 할 내용:
  - Task 002는 shell contract를 `penpot-20260721` 기준으로 전환하고 Search sidebar 제거/전역 검색 진입 계약을 강화해야 한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] 남은 목표는 실제 shell과 route UI를 Penpot `20260721`에 맞춰 적용하는 것이다.
- [x] 다음 우선순위는 Phase 2 `Design Tokens and Shared Workspace Shell`이다.
- [x] 다음 태스크는 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크는 shell design reference, navigation order, topbar global search contract를 포함한다.
- [x] 다음 태스크는 테스트와 검증을 포함해야 한다.
- [x] 다음 태스크는 `AGENTS.md` 원칙과 충돌하지 않는다.
- [x] 다음 태스크 파일명은 `.tasks/task002.md`다.
- [x] 다음 태스크 `.tasks/task002.md`를 생성하고 즉시 실행했다.
- [x] Task 002는 shell design reference, navigation order, topbar global search contract를 검증했다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
