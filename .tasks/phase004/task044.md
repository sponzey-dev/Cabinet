# Task 044. Native Packaged Smoke and Runtime Boundary Verification

## 1. Task Purpose

- [x] 이 태스크의 목적은 packaged GUI smoke에서 사용한 native command boundary와 Rust runtime contract가 현재 구현과 일치하는지 검증하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 11의 packaged app verification과 Phase 7-9의 Canvas, Attachments, Backup durable runtime 목표에 기여한다.
- [x] 완료 후 Rust packaged smoke contract와 핵심 runtime tests가 통과했다.

## 2. Current Context

- [x] `task040`에서 packaged GUI initial smoke가 통과했다.
- [x] `task041`에서 packaged GUI restart smoke가 통과했다.
- [x] `task042`에서 final evidence/source fingerprint/accessibility/visual contract tests가 통과했다.
- [x] `task043`에서 주요 route UI render/interaction tests가 통과했다.

## 3. Scope

### Included

- [x] `cargo test -p cabinet-desktop-shell --test packaged_ui_smoke_contract`를 실행한다.
- [x] 핵심 runtime tests 중 document/canvas/asset/backup/graph packaged workflow와 직접 연결되는 테스트를 실행한다.
- [x] 실패가 있으면 native boundary 또는 DTO mapping mismatch를 stable error 기준으로 수정한다.

### Excluded

- [x] 전체 workspace exhaustive cargo test는 이 태스크에서 필수로 하지 않는다.
- [x] 새 기능 구현은 실패 원인이 명확할 때만 최소 수정한다.
- [x] Git commit 또는 push는 이 태스크에서 수행하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: packaged UI smoke Rust report contract를 검증한다.
- [x] 입력: `apps/desktop/src-tauri/tests/packaged_ui_smoke_contract.rs`.
- [x] 출력: cargo test pass/fail.
- [x] 성공 조건: native smoke report parser와 required marker contract가 통과한다.
- [x] 실패 조건: Rust report validation이 TS smoke output과 불일치한다.

### Functional Unit 2

- [x] 구현할 기능: Canvas, asset, backup, graph runtime boundary를 검증한다.
- [x] 입력: selected Rust runtime integration tests.
- [x] 출력: cargo test pass/fail.
- [x] 성공 조건: packaged GUI smoke가 사용하는 native command DTO와 durable store가 일관된다.
- [x] 실패 조건: DTO mapping, durable readback, projection rebuild, attachment import, backup/restore 중 하나가 깨진다.

## 5. Architecture Notes

- [x] 변경되는 계층은 native adapter/runtime boundary로 제한했다.
- [x] 도메인, 유스케이스, 어댑터, 인프라 책임을 구분했다.
- [x] 외부 filesystem 접근은 Rust adapter/runtime test boundary에만 위치한다.
- [x] UI 또는 TS evidence 타입을 Rust domain에 추가하지 않았다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값은 새로 추가하지 않았다.
- [x] test root는 temp directory 또는 explicit argument로 전달한다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않았다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않았다.
- [x] test output을 production log로 연결하지 않았다.
- [x] 민감 정보와 과도한 내부 상태를 기록하지 않았다.

### Field Debug Log

- [x] Field Debug Log는 필요하지 않다.
- [x] 활성화 조건을 추가하지 않았다.
- [x] 민감 정보 마스킹 기준을 변경하지 않았다.

### Development Log

- [x] Development Log는 cargo test output과 task completion report로 한정했다.
- [x] 프로덕션 기본 동작에 포함되지 않도록 했다.
- [x] raw document body, absolute profile path, internal IDs를 user-facing evidence text에 포함하지 않았다.

## 8. State Machine Requirements

- [x] packaged smoke report state와 native runtime operation states를 기존 contract로 검증했다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 추가하지 않았다.
- [x] 실패 상태와 종료 상태는 cargo failing test name으로 표현한다.
- [x] 상태 전이를 테스트 가능하게 유지했다.

## 9. TDD Plan

- [x] native boundary test bundle을 먼저 실행했다.
- [x] 실패 테스트가 있으면 실패 이름과 mismatch를 기록한다.
- [x] 실패가 native boundary regression이면 최소 구현을 작성한다.
- [x] 외부 의존성은 temp root와 test fixture로 대체했다.
- [x] 설정 값 전달 방식 테스트를 확인했다.
- [x] 로그 정책 검증 테스트를 확인했다.
- [x] 테스트 통과 후 구조를 정리했다.

## 10. Implementation Checklist

- [x] `.tasks/task044.md`를 생성했다.
- [x] Rust packaged/native boundary test bundle을 실행했다.
- [x] 실패가 있으면 원인을 확인했다.
- [x] 필요한 경우 최소 수정했다.
- [x] 관련 테스트를 다시 실행했다.
- [x] 계층 간 의존성을 확인했다.
- [x] 외부 의존성이 native boundary에만 있는지 확인했다.
- [x] 설정 값 전달 방식이 명시적인지 확인했다.
- [x] 완료 결과를 기록했다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] Rust packaged/native boundary tests가 모두 통과한다.
- [x] packaged smoke report contract가 TS smoke output과 일치한다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 명시적 상태로 표현되었다.
- [x] 검증 작업과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - Rust packaged smoke report contract와 핵심 native runtime integration tests를 실행했다.
  - 테스트 결과 63개가 모두 통과했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - 생성/수정: `.tasks/task044.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `cargo test -p cabinet-desktop-shell --test packaged_ui_smoke_contract --test canvas_runtime_tests --test document_attachment_mutation_runtime_tests --test document_assets_runtime_tests --test backup_recovery_runtime_tests --test backup_recovery_transport_contract_tests --test global_graph_runtime_tests --test knowledge_graph_runtime_tests`: pass
- [x] 검증한 항목을 기록한다.
  - backup recovery runtime and transport contract
  - Canvas durable runtime, mutation, text edit, graph projection, restart readback
  - document asset and attachment mutation runtime
  - global/local knowledge graph runtime
  - packaged UI smoke report contract, initial and restart marker requirements
- [x] 남은 위험 요소를 기록한다.
  - 이번 태스크는 전체 workspace exhaustive `cargo test`를 수행하지 않았다. Phase 11 완료 판정에는 packaged smoke, route UI, evidence, selected native boundary tests를 사용한다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - `.tasks/plan.md`의 현 목표는 task040-task044의 검증 세트 기준으로 완료 상태다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [x] 현재 plan 목표는 검증 기준상 완료되어 추가 태스크를 생성하지 않는다.

## 14. Stop Conditions

- [x] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
