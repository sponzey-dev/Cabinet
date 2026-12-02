# Task 027. Search 내부 도구 route와 primary navigation 계약 분리

## 1. Task Purpose

- [x] 이 태스크의 목적은 Search를 사용자 sidebar 메뉴가 아니라 상단 global search overlay용 내부 route로 명확히 분리하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point`와 `Non-Negotiable Design Fidelity Rules`의 Search 메뉴 제거 기준에 기여한다.
- [x] 완료 후 shell contract는 primary navigation routes와 global tool routes를 별도 상수로 제공하고, Search가 primary menu 요구사항으로 되살아나는 것을 테스트로 방지한다.

## 2. Current Context

- [x] Workspace shell model은 navigation에서 Search를 필터링하지만, route definition과 available action validation에는 Search가 섞여 있다.
- [x] 현재 UI는 sidebar에 Search를 표시하지 않지만, 계약 이름만 보면 Search가 일반 route action처럼 오해될 수 있다.
- [x] plan은 Search를 sidebar route가 아니라 topbar와 `Cmd+K` overlay로만 진입하도록 요구한다.
- [x] 이번 태스크는 동작 변경보다 계약 정리 성격이 강하다.

## 3. Scope

### Included

- [x] `WORKSPACE_SHELL_PRIMARY_ROUTES`와 `WORKSPACE_SHELL_GLOBAL_TOOL_ROUTES`를 정의한다.
- [x] shell navigation은 primary routes만 사용하도록 고정한다.
- [x] available action validation은 primary routes만 필수로 요구하고 Search를 필수 메뉴 action으로 요구하지 않는다.

### Excluded

- [x] DesktopRoute의 internal Search route 제거는 다루지 않는다.
- [x] global search overlay lifecycle 변경은 다루지 않는다.
- [x] 검색 결과 rendering과 native search command는 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: workspace shell route 상수를 primary와 global tool로 분리한다.
- [x] 입력: route definition.
- [x] 출력: primary navigation list와 global tool route list.
- [x] 성공 조건: primary list는 `Home`, `Document`, `Graph`, `Canvas`, `Assets`, `Backup`만 포함한다.
- [x] 실패 조건: `Search`가 primary list에 포함되면 테스트가 실패한다.

### Functional Unit 2

- [x] 구현할 기능: available action validation에서 Search를 필수 sidebar action으로 요구하지 않는다.
- [x] 입력: `availableActions`.
- [x] 출력: primary route 누락만 `SHELL_ACTION_MISSING`.
- [x] 성공 조건: Search가 빠져도 shell model 생성이 가능하고 navigation에 Search가 없다.
- [x] 실패 조건: Backup 등 primary route가 빠지면 기존처럼 실패한다.

## 5. Architecture Notes

- [x] 변경 계층은 UI contract와 UI tests에 한정한다.
- [x] 도메인, 유스케이스, 인프라 계층은 변경하지 않는다.
- [x] 외부 시스템 접근은 없다.
- [x] Search route 자체는 route/controller 내부 상태 표현으로 유지한다.
- [x] 사용자-facing navigation은 primary route 상수를 통해서만 생성한다.
- [x] 내부 tool route와 visible navigation route의 차이를 타입/상수로 드러낸다.

## 6. Configuration Rules

- [x] 새 설정 파일, 환경 변수, runtime config를 추가하지 않는다.
- [x] Search 표시 여부를 외부 설정으로 만들지 않는다.
- [x] Penpot `20260721` 기준은 production runtime 설정이 아니라 source contract로 유지한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Development Log는 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] 기존 global search overlay 상태머신과 route controller를 유지한다.
- [x] Search를 visible menu flag로 관리하지 않는다.

## 9. TDD Plan

- [x] `WORKSPACE_SHELL_PRIMARY_ROUTES`에 Search가 없다는 실패 테스트를 먼저 작성한다.
- [x] `WORKSPACE_SHELL_GLOBAL_TOOL_ROUTES`에 Search가 있다는 실패 테스트를 먼저 작성한다.
- [x] Search가 `availableActions`에서 빠져도 shell model이 생성된다는 실패 테스트를 먼저 작성한다.
- [x] primary route 누락은 계속 실패한다는 기존 테스트를 유지한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] workspace shell contract 상수를 추가한다.
- [x] navigation 생성과 필수 action validation을 primary route 기준으로 변경한다.
- [x] 기존 route render 테스트를 갱신한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책과 충돌하는 새 로그가 없다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름을 flag 조합으로 추가하지 않았다.
- [x] 리팩터링과 기능 변경이 계약 정리 범위로 제한되었다.

## 12. Completion Report

- [x] 수행한 변경 사항: Search route를 primary navigation 필수 action에서 분리하고 global tool route로 명시했다.
- [x] 생성하거나 수정한 파일: `.tasks/task027.md`, `.tasks/task026.md`, `apps/desktop/src/workspace_shell_contract.ts`, `apps/desktop/tests/workspace_shell_contract_tests.ts`, `apps/desktop/tests/ui_action_inventory_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/ui_action_inventory_tests.ts` 통과.
- [x] 검증한 항목: Search sidebar 비노출, primary route validation, route action inventory 호환성.
- [x] 남은 위험 요소: package-level UI legacy search panel 타입은 남아 있으나 현재 desktop shell navigation에는 노출되지 않는다.
- [x] 후속 태스크에서 이어받아야 할 내용: global search overlay keyboard/focus 상태와 visual evidence를 더 검증해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 Phase 5 keyboard/focus/overlay state evidence와 Phase 6 Knowledge Map fidelity다.
- [x] 다음 우선순위는 global search overlay의 keyboard/focus evidence를 고정하는 것이다.
- [x] 다음 태스크는 기능 2~3개 단위를 넘지 않도록 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
