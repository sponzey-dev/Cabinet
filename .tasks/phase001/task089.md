# Task 089. 실행 가능한 완료 증거와 현재 소스 릴리스 게이트

## 1. Task Purpose

- [x] Rust 전체 테스트, architecture/config/log 감사와 34개 DoD를 현재 source fingerprint에 묶는다.
- [x] `Passed` 상수만 생성하는 기존 증거를 실제 command receipt와 validator-backed evidence로 대체한다.
- [x] current worktree가 `.tasks/plan.md`의 모든 완료 조건을 증명하는지 최종 감사할 수 있게 한다.

## 2. Current Context

- [x] Task 088에서 package keyboard workflow의 직접 증거를 추가했다.
- [x] 기존 final gate는 desktop Node tests를 실행하지만 Rust에는 `cargo check`만 실행한다.
- [x] 기존 ARCH/CONFIG/LOG/TIDY artifact는 source audit 결과를 읽지 않고 통과 상수를 생성한다.
- [x] 기존 geometry/performance/package artifact는 실제 실행 결과와 fingerprint를 가진다.

## 3. Scope

### Included

- [x] `cargo test --workspace --all-targets` 성공과 Rust source fingerprint를 atomic receipt로 기록한다.
- [x] domain dependency, usecase I/O, bootstrap 환경 접근과 release output 민감정보 정책을 실제 source/artifact에서 감사한다.
- [x] DoD 1~34가 각각 하나 이상의 구체적 evidence를 갖는 current-source completion matrix를 생성하고 검증한다.

### Excluded

- [x] 기존 서버/SaaS 기능을 현재 제품 release journey에 포함하지 않는다.
- [x] 사용자 기존 포맷 차이나 unrelated dirty 변경을 자동 수정하지 않는다.
- [x] 테스트 이름 또는 파일 존재만으로 기능 성공을 추정하지 않는다.

## 4. Functional Units

### Functional Unit 1. Rust test receipt

- [x] 입력은 현재 Rust source와 `cargo test --workspace --all-targets` command다.
- [x] 성공 출력은 command, exit status, source fingerprint와 sanitized timestamp 없는 receipt다.
- [x] test 실패, spawn 실패 또는 stale fingerprint는 gate 실패다.

### Functional Unit 2. Boundary and security audit

- [x] Domain에서 framework/DB/filesystem/network/environment import를 거부한다.
- [x] Usecase에서 직접 filesystem/network/DB 접근을 거부하고 environment 접근을 bootstrap 경계로 제한한다.
- [x] current release outputs에서 document body, filename, absolute path, token/secret fixture를 거부한다.

### Functional Unit 3. DoD evidence matrix

- [x] requirement ID `DOD-001`~`DOD-034`를 누락과 중복 없이 요구한다.
- [x] 각 evidence는 current fingerprint 또는 current app/package artifact와 연결된다.
- [x] command receipt, geometry, responsive, performance, package와 boundary audit 중 실패/stale 항목이 있으면 완료를 거부한다.

## 5. Architecture Notes

- [x] audit logic은 release harness에만 두고 production domain/usecase를 변경하지 않는다.
- [x] source fingerprint 계산을 한 helper 계약으로 고정한다.
- [x] 외부 process와 파일 읽기는 harness boundary에서만 수행한다.
- [x] report에는 경로 원문, 문서 원문, asset bytes와 credential을 기록하지 않는다.

## 6. Configuration Rules

- [x] 새 환경 변수와 외부 config를 추가하지 않는다.
- [x] audit target과 정책은 immutable source manifest로 전달한다.
- [x] process 실행 중 환경 값을 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] release command는 stable marker, count, fingerprint와 error code만 출력한다.

### Field Debug Log

- [x] Field Debug를 활성화하지 않으며 desktop 기본 활성화 경로가 없음을 감사한다.

### Development Log

- [x] child test stdout은 개발 검증에만 사용하고 release JSON에 원문으로 저장하지 않는다.

## 8. State Machine Requirements

- [x] completion gate는 `NotStarted -> Testing -> Auditing -> Validating -> Passed/Failed`를 명시한다.
- [x] 하나의 command/audit 실패도 `Passed`로 전이하지 않는다.
- [x] stale fingerprint는 terminal failure다.

## 9. TDD Plan

- [x] final shell에 Rust test receipt와 audit command가 없는 RED contract를 먼저 작성한다.
- [x] boundary fixture의 forbidden dependency/env access를 거부하는 RED를 작성한다.
- [x] DoD 누락, 중복, failed/stale evidence를 거부하는 validator RED를 작성한다.
- [x] 최소 harness 구현 후 fixture tests와 실제 source audit를 통과시킨다.
- [x] 전체 Rust tests, existing release gates와 completion matrix를 실행한다.

## 10. Implementation Checklist

- [x] command/source fingerprint helper와 Rust test runner를 구현한다.
- [x] current scope boundary/security audit와 manifest를 구현한다.
- [x] DoD evidence validator/renderer/runner를 구현한다.
- [x] final shell을 새 gate 순서로 갱신한다.
- [x] 관련 unit tests와 실제 전체 gate를 실행한다.

## 11. Validation Checklist

- [x] Rust unit/integration/runtime tests가 current source에서 모두 통과한다.
- [x] domain과 usecase forbidden dependency finding이 0건이다.
- [x] runtime environment requery/mutation finding이 0건이다.
- [x] release output sensitive finding이 0건이다.
- [x] DOD-001~034가 모두 Passed이고 evidence 누락/중복이 없다.
- [x] geometry, responsive, performance, package와 keyboard evidence가 current artifact다.
- [x] final completion source fingerprint가 현재 source와 일치한다.

## 12. Completion Report

- [x] RED: Rust command receipt, forbidden boundary fixture, 누락·중복·실패·stale evidence fixture가 구현 전 의도한 이유로 실패했다.
- [x] GREEN: `scripts/run_phase013_final_release_gate.sh`가 Node 318개와 Rust 1,320개 테스트를 포함한 전체 게이트를 exit code 0으로 완료했다.
- [x] 감사 결과: 현재 범위 181개 파일을 검사했고 domain/usecase I/O, runtime 환경 재조회, Field Debug 기본 활성화, release 민감정보 finding이 모두 0건이다.
- [x] 완료 행렬: `DOD-001`~`DOD-034`가 누락·중복 없이 모두 `Passed`다.
- [x] 최종 source fingerprint는 `d4d4b54c848b58bbd8e649eb43d398110a8a62969d2610d5c727596655600a03`, packaged app fingerprint는 `ba7751bf6f402318f8eb930e20ccee5ac205db6223c04121f36af6ad7f28fa0b`다.
- [x] 전체 실행 중 제목 충돌 fixture로 projection ready count가 6이 아닌 4가 된 실패를 확인했고, 첫 줄 제목 규칙에 맞게 source fixture를 `# Source`로 분리한 뒤 targeted test와 전체 Rust suite를 다시 통과시켰다.
- [x] `git diff --check`와 이번 태스크에서 변경한 Rust 파일의 `rustfmt --check`가 통과했다. workspace 전체 `cargo fmt --all -- --check`는 이번 태스크 범위 밖 기존 파일 `crates/cabinet-adapters/tests/local_asset_external_opener_tests.rs`의 줄바꿈 차이 1건만 보고했으며 해당 사용자 변경은 수정하지 않았다.
- [x] 기존 사용자 변경과 이번 범위 밖 포맷 차이는 자동 수정하지 않았고 Windows/Linux/Web/iOS/Android, 서버/SaaS/멀티 사용자 범위는 `deferred_future`로 유지했다.

## 13. Next Task Decision Hook

- [x] gate 실패가 실제 구현 결함이면 기능 2~3개 단위의 다음 task를 생성한다.
- [x] 34개 DoD와 plan review checklist가 모두 직접 증명되면 문서를 완료 상태로 정리한다.
- [x] 증거가 약하거나 간접적이면 goal을 완료 처리하지 않는다.

## 14. Stop Conditions

- [ ] cargo test 또는 packaged app 실행 권한이 없다.
- [ ] 외부 비밀값이나 사용자 결정 없이 해결할 수 없는 실패가 발생한다.
- [ ] current source와 test environment를 신뢰할 수 없다.
