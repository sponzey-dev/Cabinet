# Task 035. Desktop TypeScript UI/evidence 통합 회귀 검증

## 1. Task Purpose

- [x] 이 태스크의 목적은 `.tasks/plan.md`의 Penpot 20260721 UI fidelity 목표에 대해 현재 desktop TypeScript UI, route, evidence, presenter, transport contract 테스트를 통합 실행하는 것이다.
- [x] 이 태스크는 Phase 10 `Shared Interaction States`, Phase 11 `Visual Fidelity Gate and Packaged App Verification`의 선행 검증에 기여한다.
- [x] 완료 후 최근 변경된 shell, graph, canvas, attachments, backup, exposure audit가 전체 desktop TypeScript 테스트 묶음과 충돌하지 않는지 확인된다.

## 2. Current Context

- [x] `task030`부터 `task034`까지 focused 테스트는 통과했다.
- [x] 현재 repository에는 많은 기존 변경이 있으며, `.tasks`는 git tracking 대상이 아니다.
- [x] plan의 final gate는 visual/package smoke까지 요구하지만, 먼저 TypeScript UI/evidence contract가 안정적이어야 한다.

## 3. Scope

### Included

- [x] `apps/desktop/tests/*.ts` 전체를 `node --test --experimental-strip-types`로 실행한다.
- [x] 실패가 있으면 plan/AGENTS 원칙에 맞춰 좁게 수정한다.
- [x] 실행 결과와 남은 제한점을 기록한다.

### Excluded

- [x] Rust `cargo test` 전체 실행은 이 태스크 범위가 아니다.
- [x] macOS packaged app build와 실제 screenshot visual comparison은 이 태스크 범위가 아니다.
- [x] Penpot MCP 재조회는 이 태스크 범위가 아니다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: Desktop TypeScript test suite 통합 실행.
- [x] 입력: `apps/desktop/tests/*.ts`.
- [x] 출력: node test pass/fail report.
- [x] 성공 조건: 모든 desktop TS 테스트가 exit code 0으로 종료된다.
- [x] 실패 조건: focused 테스트는 통과하지만 다른 route/evidence contract가 실패한다.

### Functional Unit 2

- [x] 구현할 기능: 실패 발생 시 작은 범위로 수정하거나 제한점을 기록한다.
- [x] 입력: 실패 테스트명과 오류 메시지.
- [x] 출력: 수정 patch 또는 명확한 blocker.
- [x] 성공 조건: 수정 후 관련 테스트가 통과한다.
- [x] 실패 조건: 테스트 실패를 무시하고 다음 gate로 넘어간다.

## 5. Architecture Notes

- [x] 이 태스크는 검증 태스크이며, 실패 수정이 필요할 때만 code 변경을 수행한다.
- [x] 외부 I/O는 테스트 runner 실행에 한정한다.
- [x] domain/usecase/infrastructure 계층 변경은 실패 원인이 해당 계층일 때만 수행한다.

## 6. Configuration Rules

- [x] 새 설정 파일과 환경 값을 추가하지 않는다.
- [x] 테스트 실행 중 runtime 환경 값을 삽입하거나 변경하지 않는다.
- [x] command argument로 테스트 파일 glob만 명시한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] node test output만 검증 artifact로 사용한다.
- [x] production route output에 개발 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] final gate state machine은 후속 task에서 다룬다.

## 9. TDD Plan

- [x] 이미 추가한 failing tests와 최소 구현 결과를 전체 suite로 검증한다.
- [x] 실패가 발생하면 해당 실패를 좁은 테스트로 재현한 뒤 수정한다.
- [x] 수정 후 전체 또는 관련 suite를 다시 실행한다.

## 10. Implementation Checklist

- [x] desktop TS 전체 테스트 명령을 실행한다.
- [x] 실패가 있으면 원인을 확인한다.
- [x] 필요한 경우 최소 수정한다.
- [x] 모든 테스트 결과를 기록한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책과 충돌하는 새 로그가 없다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름을 flag 조합으로 만들지 않았다.
- [x] 기능 변경과 검증 작업을 분리했다.

## 12. Completion Report

- [x] 수행한 변경 사항: desktop TypeScript UI/evidence 통합 테스트를 실행했고, 발견된 dynamic action 분류 누락과 search benchmark fake client 누락을 수정했다.
- [x] 생성하거나 수정한 파일: `.tasks/task035.md`, `apps/desktop/src/core_ui_action_manifest.ts`, `apps/desktop/src/current_conditional_ui_action_families.ts`, `apps/desktop/tests/current_source_evidence_tests.ts`, `apps/desktop/tests/query_render_benchmark.ts`.
- [x] 실행한 테스트 명령과 결과: 첫 `node --test --experimental-strip-types apps/desktop/tests/*.ts`는 `current_source_evidence_tests.ts`, `query_render_benchmark.ts` 2개 실패. 수정 후 `node --test --experimental-strip-types apps/desktop/tests/current_source_evidence_tests.ts apps/desktop/tests/query_render_benchmark.ts` 통과. 최종 `node --test --experimental-strip-types apps/desktop/tests/*.ts` 통과.
- [x] 검증한 항목: formatting toolbar 동적 action contract 분류, search benchmark의 document/asset search boundary, desktop UI route/render/controller/evidence TypeScript suite 통합 통과.
- [x] 남은 위험 요소: Rust 전체 테스트, packaged app smoke, Penpot screenshot visual comparison은 별도 gate로 남아 있다.
- [x] 후속 태스크에서 이어받아야 할 내용: Rust/domain/usecase/adapter regression 또는 packaged visual gate를 진행해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 Rust regression, packaged app smoke, visual fidelity evidence다.
- [x] 다음 우선순위는 Rust workspace test 또는 packaged app smoke 중 현재 실행 가능한 검증을 선택하는 것이다.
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
