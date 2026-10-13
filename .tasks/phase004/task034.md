# Task 034. Canvas toolbar visual contract 충돌 정리

## 1. Task Purpose

- [x] 이 태스크의 목적은 Canvas toolbar가 자동 정렬 preview 중에도 주요 버튼을 숨기지 않는 최신 계약과 shared visual contract 테스트를 일치시키는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 7 `Canvas / Stable Tooling`, Phase 10 `Shared Interaction States`, Phase 11 `Visual Fidelity Gate`에 기여한다.
- [x] 완료 후 Canvas toolbar는 기본 viewport에서 horizontal overflow를 안전하게 허용하고, 좁은 viewport에서는 wrapping과 bounded select width를 유지한다.

## 2. Current Context

- [x] `desktop_react_exploration_surfaces_tests.ts`는 Canvas arrange preview에서 `.canvas-toolbar`의 `overflow-x: auto`, `overflow-y: hidden`을 요구한다.
- [x] `shared_shell_visual_contract_tests.ts`는 과거 계약으로 `.canvas-toolbar`의 `overflow-x: auto`를 금지한다.
- [x] 두 테스트가 서로 충돌하므로 plan 목표에 맞춰 shared visual contract를 갱신해야 한다.

## 3. Scope

### Included

- [x] shared visual contract에서 Canvas toolbar horizontal overflow 허용을 명시한다.
- [x] `scrollbar-gutter: stable`과 narrow viewport wrapping 기준을 함께 검증한다.
- [x] Canvas exploration surface 테스트와 shared visual contract 테스트를 같이 실행한다.

### Excluded

- [x] Canvas UI 구현 CSS는 변경하지 않는다.
- [x] Canvas mutation, auto arrange state machine, renderer는 변경하지 않는다.
- [x] Penpot layout을 임의 변형하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: shared visual contract 테스트를 최신 Canvas toolbar 기준으로 갱신한다.
- [x] 입력: `apps/desktop/public/styles.css`.
- [x] 출력: passing visual contract test.
- [x] 성공 조건: base toolbar는 `overflow-x: auto`, `overflow-y: hidden`, `scrollbar-gutter: stable`을 요구한다.
- [x] 실패 조건: shared visual test가 auto arrange 버튼 visibility 계약과 충돌한다.

### Functional Unit 2

- [x] 구현할 기능: minimum viewport에서는 wrapping과 select max-width를 계속 검증한다.
- [x] 입력: CSS media query.
- [x] 출력: bounded toolbar contract.
- [x] 성공 조건: `@media (max-width: 1280px)`에서 `flex-wrap: wrap`과 select `max-width: 180px`가 유지된다.
- [x] 실패 조건: horizontal overflow만 허용하고 좁은 화면 wrapping 검증이 사라진다.

## 5. Architecture Notes

- [x] 변경 계층은 test contract layer에 한정한다.
- [x] production route component, domain, usecase, infra는 변경하지 않는다.
- [x] CSS token/visual contract를 테스트로 고정한다.

## 6. Configuration Rules

- [x] 새 환경 값과 설정 파일을 추가하지 않는다.
- [x] viewport 기준은 CSS/test contract로 고정한다.
- [x] runtime 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Development Log는 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] Canvas auto arrange state machine에는 영향을 주지 않는다.

## 9. TDD Plan

- [x] 기존 충돌 테스트 실패를 확인한다.
- [x] shared visual contract를 최신 visible toolbar 기준으로 수정한다.
- [x] Canvas arrange preview test와 shared visual contract test를 함께 통과시킨다.

## 10. Implementation Checklist

- [x] 실패하는 테스트를 확인했다.
- [x] obsolete `overflow-x` 금지 assertion을 제거했다.
- [x] 최신 `overflow-x: auto`, `overflow-y: hidden`, `scrollbar-gutter: stable` assertion을 추가했다.
- [x] 관련 테스트를 실행했다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 확인되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책과 충돌하는 새 로그가 없다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름을 flag 조합으로 만들지 않았다.
- [x] test contract 정리로 범위를 제한했다.

## 12. Completion Report

- [x] 수행한 변경 사항: shared visual contract의 Canvas toolbar overflow 기준을 최신 구현과 plan 목표에 맞게 수정했다.
- [x] 생성하거나 수정한 파일: `.tasks/task034.md`, `apps/desktop/tests/shared_shell_visual_contract_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/shared_shell_visual_contract_tests.ts apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts` 통과.
- [x] 검증한 항목: toolbar horizontal overflow 허용, vertical clipping 방지, stable scrollbar gutter, narrow viewport wrapping 유지.
- [x] 남은 위험 요소: 실제 screenshot에서 버튼 위치와 Penpot spacing은 final visual gate에서 계속 확인해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용: final packaged visual/evidence gate가 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 final visual fidelity gate와 packaged app verification이다.
- [x] 다음 우선순위는 현재 변경 범위의 통합 테스트를 실행해 route/render/evidence 회귀를 확인하는 것이다.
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
