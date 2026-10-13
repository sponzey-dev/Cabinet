# Task 036. Rust domain/usecase/adapter/runtime 통합 회귀 검증

## 1. Task Purpose

- [x] 이 태스크의 목적은 `.tasks/plan.md`와 `AGENTS.md`가 요구하는 Clean/Layered Architecture 경계가 Rust domain, usecase, ports, adapters, platform, Tauri runtime 테스트에서 유지되는지 검증하는 것이다.
- [x] 이 태스크는 Phase 11 `Visual Fidelity Gate and Packaged App Verification`의 선행 조건인 current source regression 검증에 기여한다.
- [x] 완료 후 TypeScript UI/evidence 검증뿐 아니라 Rust core/runtime 변경도 현재 source 기준으로 통과했는지 확인된다.

## 2. Current Context

- [x] `task035`에서 desktop TypeScript suite 630개 테스트가 통과했다.
- [x] 현재 변경 범위에는 Rust domain/usecase/adapter/runtime 파일도 다수 포함되어 있다.
- [x] plan 완료를 주장하려면 UI만 아니라 document, attachment, graph, canvas, backup core behavior도 회귀가 없어야 한다.

## 3. Scope

### Included

- [x] `cargo test --workspace`를 실행한다.
- [x] 실패가 있으면 실패 테스트명과 오류 메시지를 기준으로 좁게 수정한다.
- [x] 실행 결과와 남은 제한점을 기록한다.

### Excluded

- [x] macOS packaged app build와 visual screenshot comparison은 이 태스크 범위가 아니다.
- [x] 외부 DB, 외부 검색 서버, Git CLI, 네트워크 연동 테스트는 실행하지 않는다.
- [x] 유예 플랫폼 Web/iOS/Android/Windows/Linux 인증은 실행하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: Rust workspace test suite 통합 실행.
- [x] 입력: Cargo workspace.
- [x] 출력: cargo test pass/fail report.
- [x] 성공 조건: workspace 테스트가 exit code 0으로 종료된다.
- [x] 실패 조건: Rust core/runtime 회귀가 있는데 phase completion으로 넘어간다.

### Functional Unit 2

- [x] 구현할 기능: 실패 발생 시 좁은 수정 또는 명확한 제한점 기록.
- [x] 입력: 실패 테스트명과 오류 메시지.
- [x] 출력: 수정 patch 또는 blocker report.
- [x] 성공 조건: 수정 후 관련 테스트가 통과한다.
- [x] 실패 조건: 실패를 무시하거나 unrelated 변경을 되돌린다.

## 5. Architecture Notes

- [x] 이 태스크는 검증 태스크이며, 실패 수정이 필요할 때만 code 변경을 수행한다.
- [x] domain이 UI/Tauri/filesystem에 의존하지 않는지 테스트 실패와 import 구조로 확인한다.
- [x] 외부 I/O는 Cargo test가 다루는 boundary adapter 테스트에 한정한다.

## 6. Configuration Rules

- [x] 새 설정 파일과 환경 값을 추가하지 않는다.
- [x] 테스트 중 runtime 환경 값을 삽입하거나 변경하지 않는다.
- [x] 로컬 기본 실행이 외부 서비스에 의존하지 않는다는 기존 테스트를 유지한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Cargo test output만 검증 artifact로 사용한다.
- [x] production runtime 로그 정책을 변경하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] attachment, restore, backup, canvas mutation state machine 테스트가 통합 suite에 포함되는지 확인한다.

## 9. TDD Plan

- [x] 기존 Rust 테스트 전체를 통합 실행한다.
- [x] 실패가 발생하면 해당 failing test를 좁게 재현한 뒤 수정한다.
- [x] 수정 후 관련 test와 workspace test를 다시 실행한다.

## 10. Implementation Checklist

- [x] `cargo test --workspace`를 실행한다.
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
- [x] 검증 작업과 기능 변경을 분리했다.

## 12. Completion Report

- [x] 수행한 변경 사항: Rust workspace 통합 테스트를 실행했다.
- [x] 생성하거나 수정한 파일: `.tasks/task036.md`.
- [x] 실행한 테스트 명령과 결과: `cargo test --workspace` 통과.
- [x] 검증한 항목: Rust domain/usecase/port/adapter/platform/Tauri runtime regression 통과.
- [x] 남은 위험 요소: packaged app smoke와 Penpot screenshot visual comparison은 별도 gate로 남아 있다.
- [x] 후속 태스크에서 이어받아야 할 내용: packaged app 실행/visual evidence 확인.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 packaged app smoke와 visual fidelity evidence다.
- [x] 다음 우선순위는 현재 실행 가능한 packaged smoke 또는 app launch 확인이다.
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
