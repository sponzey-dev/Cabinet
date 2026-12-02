# Task 005. Packaged macOS Smoke Evidence 결속

## 1. Task Purpose

- [x] packaged UI 초기·재시작 결과를 current source/app fingerprint와 결속된 fail-closed evidence로 만든다.
- [x] `.tasks/plan.md` Phase 0 packaged journey와 Section 7.2 evidence record 계약에 기여한다.
- [x] 완료 후 출력 문자열만 존재하거나 stale fingerprint인 smoke를 Passed로 인정하지 않아야 한다.

## 2. Current Context

- [x] task004에서 82개 source fingerprint와 action evidence 경로를 검증했다.
- [x] Tauri binary는 `--packaged-ui-smoke`와 `--packaged-ui-smoke-restart`를 지원한다.
- [x] native validator는 count/boolean을 검증하지만 source/app fingerprint를 report에 포함하지 않는다.
- [x] 개발용 실행 스크립트 외 새 smoke 스크립트는 추가하지 않는다.

## 3. Scope

### Included

- [x] 초기 smoke stdout의 terminal status/count/p95/workflow booleans를 parse·검증한다.
- [x] 동일 profile 재시작 stdout의 attachment durable readback을 parse·검증한다.
- [x] source/app fingerprint와 두 결과로 immutable evidence record를 만든다.

### Excluded

- [x] 제품 UI와 native smoke 동작 자체는 변경하지 않는다.
- [x] 새 shell script를 추가하지 않는다.
- [x] screenshot pixel/viewport baseline은 다음 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 초기 stdout과 p95 budget을 입력받아 typed result를 반환한다.
- [x] terminal passed, error 0, native sample/coverage 기준, p95 budget과 필수 workflow true일 때만 성공한다.
- [x] missing/duplicate/malformed/failed field는 안정적 error로 거부한다.
- [x] stdout에 사용자 본문/path가 있어도 evidence에 복사하지 않는다.

### Functional Unit 2

- [x] restart stdout을 입력받아 typed result를 반환한다.
- [x] terminal passed, error 0과 attachment restart readback true일 때 성공한다.
- [x] 같은 profile이 아닌 실행을 aggregate에서 결합하지 않는다.
- [x] failed stage는 안정적 code만 유지한다.

### Functional Unit 3

- [x] source/app fingerprint, profile identity hash와 두 typed result를 입력받는다.
- [x] 모든 fingerprint 형식과 결과가 유효할 때 immutable Passed evidence를 만든다.
- [x] fingerprint 누락/동일하지 않은 profile/실패 result는 거부한다.
- [x] 절대 path, 문서 내용과 원본 파일명을 record에 넣지 않는다.

## 5. Architecture Notes

- [x] release test adapter만 추가하고 제품 계층은 변경하지 않는다.
- [x] parser/aggregate는 filesystem, process와 분리된 순수 함수다.
- [x] process 실행과 hashing은 호출 adapter 책임이다.
- [x] 제품 외부 I/O를 추가하지 않는다.
- [x] typed input/output과 stable error code를 정의한다.
- [x] 전역 상태와 환경 조회를 사용하지 않는다.

## 6. Configuration Rules

- [x] p95 budget은 명시적 인자다.
- [x] profile/fingerprint는 명시적 입력이다.
- [x] 환경 변수를 읽지 않는다.
- [x] runtime 설정 변경이 없다.
- [x] 외부 설정 파일이 없다.
- [x] test는 DTO를 직접 생성한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] smoke stdout을 제품 로그로 취급하지 않는다.
- [x] 사용자 원문을 evidence에 넣지 않는다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다.
- [x] 활성화 조건이 없다.
- [x] 마스킹되지 않은 profile/path를 기록하지 않는다.
- [x] 보존 로그가 없다.

### Development Log

- [x] fingerprint, count, duration, status와 stable code만 evidence에 허용한다.
- [x] production 기본 실행에 포함하지 않는다.
- [x] smoke 명시 실행에서만 stdout이 발생한다.

## 8. State Machine Requirements

- [x] 새 제품 상태머신은 없다.
- [x] evidence는 `InitialPassed -> RestartPassed -> Complete` 순서를 요구한다.
- [x] 실패 result를 boolean으로 덮지 않는다.
- [x] 초기 실패 후 restart만으로 완료하지 않는다.
- [x] 동일 profile guard를 적용한다.
- [x] terminal은 Passed 또는 stable failure다.
- [x] 순수 함수로 테스트한다.

## 9. TDD Plan

- [x] malformed/failed/partial stdout과 fingerprint mismatch 테스트를 먼저 작성한다.
- [x] parser와 aggregate를 테스트한다.
- [x] 실제 형식의 초기·재시작 성공 fixture를 테스트한다.
- [x] duplicate/missing/error/p95/profile mismatch를 테스트한다.
- [x] 300ms와 native count 경계를 테스트한다.
- [x] process/filesystem은 test double 바깥이다.
- [x] 설정은 명시적 인자다.
- [x] 민감 field 부재를 테스트한다.
- [x] 순서 guard를 명시한다.
- [x] 최소 구현을 작성한다.
- [x] parser 중복을 정리한다.

## 10. Implementation Checklist

- [x] 테스트를 먼저 작성한다.
- [x] RED를 확인한다: 계약 모듈 부재로 `ERR_MODULE_NOT_FOUND`가 발생했다.
- [x] 최소 구현을 작성한다.
- [x] release adapter 경계를 확인한다.
- [x] 제품 I/O가 추가되지 않았는지 확인한다.
- [x] 명시적 input 전달을 확인한다.
- [x] 제품 로그가 없는지 확인한다.
- [x] 순서와 profile guard를 정의했다.
- [x] 중복을 정리한다.
- [x] unit 및 실제 packaged smoke를 실행한다.

## 11. Validation Checklist

- [x] 세 기능이 완료되었다.
- [x] unit/actual smoke가 통과한다.
- [x] RED 기록이 있다.
- [x] Domain/Usecase는 변경되지 않는다.
- [x] input/output이 명시적이다.
- [x] 환경 값을 재조회하지 않는다.
- [x] 전역 설정이 없다.
- [x] 로그 정책을 지킨다.
- [x] production Development Log가 없다.
- [x] 순서 guard가 명시적이다.
- [x] 이전 기능과 목적이 분리됐다.

## 12. Completion Report

- [x] 변경: fail-closed stdout parser, 동일 profile guard, immutable fingerprint evidence aggregate를 추가했다.
- [x] 파일: `apps/desktop/src/packaged_smoke_evidence_contract.ts`, `apps/desktop/tests/packaged_smoke_evidence_contract_tests.ts`를 생성했다.
- [x] 테스트: RED를 확인한 뒤 focused 5/5, 전체 로컬 desktop TypeScript 430/430을 통과했다.
- [x] 실제 smoke: initial/restart 모두 passed, sample 200, p95 19ms, action 112, durable readback 40, restart readback true다.
- [x] fingerprint: source 83 files `b4976d...ed3c6`, app `9f5cd8...f3db1`, profile `768312...8ba1`로 결속했다.
- [x] 남은 위험: 실제 viewport screenshot, nonblank pixel, action geometry와 overflow evidence는 아직 current fingerprint에 결속되지 않았다.
- [x] 다음 태스크는 screenshot/viewport visual evidence를 current source/app fingerprint에 결속한다.

## 13. Next Task Decision Hook

- [x] 최종 목표를 확인했고 Phase 0 visual evidence가 남아 있어 미도달이다.
- [ ] 도달 시 중지한다.
- [x] 남은 목표에서 viewport screenshot, nonblank pixel, geometry evidence를 우선 대상으로 정리했다.
- [x] stale visual 증거가 release gate를 통과할 수 없게 만드는 작업을 최우선으로 골랐다.
- [x] 기능 3개로 제한한다.
- [x] 테스트와 실제 viewport 검증을 포함한다.
- [x] `AGENTS.md`와 충돌하지 않는다.
- [x] 다음 번호는 `task006.md`다.
- [x] 다음 태스크를 생성한다.
- [x] 즉시 실행한다.

## 14. Stop Conditions

- [ ] 계획 목표에 도달했다.
- [ ] 요구가 불명확하다.
- [ ] 외부 권한이 없다.
- [ ] `AGENTS.md` 충돌이 있다.
- [ ] 검증 환경이 없다.
- [ ] 구조 재설계가 필요하다.
- [ ] 사용자 결정이 필요하다.
