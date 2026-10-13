# Task 003. 검색·조회 Render Benchmark Fail-Closed 계약

## 1. Task Purpose

- [x] marker, result count, error count 또는 p95가 기준과 다르면 benchmark가 반드시 실패하도록 한다.
- [x] `.tasks/plan.md` Phase 0 benchmark assertion과 Section 12의 p95 300ms 증거 신뢰성에 기여한다.
- [x] 완료 후 개별 query와 전체 benchmark가 기계 판독 가능한 Passed/Failed 결과와 non-zero exit를 가져야 한다.

## 2. Current Context

- [x] task002까지 action inventory와 shell callback 검증을 완료했고 desktop TypeScript 414개가 통과했다.
- [x] 현재 `query_render_benchmark.ts`는 mismatch를 출력하지만 `process.exitCode`를 설정하지 않는다.
- [x] 과거 marker/result mismatch와 `error_count=200` 출력이 성공 프로세스로 끝날 수 있었다.
- [x] native Rust benchmark는 error와 p95 실패 시 이미 exit 2를 반환한다.

## 3. Scope

### Included

- [x] 개별 render measurement의 marker/result/error/p95/sample assertion을 순수 판정 함수로 만든다.
- [x] 전체 query 결과를 aggregate해 안정적 summary를 출력한다.
- [x] 하나라도 실패하면 render benchmark process가 exit 2를 반환한다.

### Excluded

- [x] fixture 규모와 query 구현 자체를 변경하지 않는다.
- [x] Rust native benchmark 구조를 변경하지 않는다.
- [x] UI 기능과 사용자 로그를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 입력은 query ID, marker/result match, error count, p95, budget, sample count다.
- [x] 모든 assertion이 참이면 `Passed`와 빈 failure code를 반환한다.
- [x] marker/result/error/p95/sample 중 하나라도 어긋나면 해당 안정적 failure code를 반환한다.
- [x] NaN, infinity, 음수 count와 빈 query ID는 invalid measurement로 실패한다.

### Functional Unit 2

- [x] 입력은 모든 query 판정 결과이고 출력은 overall status와 실패 query 목록이다.
- [x] 전부 Passed일 때만 overall Passed다.
- [x] 빈 결과, 중복 query ID 또는 하나의 Failed가 있으면 overall Failed다.
- [x] 사용자 데이터나 HTML 원문을 summary에 포함하지 않는다.

### Functional Unit 3

- [x] benchmark main은 모든 query 측정 뒤 overall summary를 출력한다.
- [x] overall Failed이면 `process.exitCode = 2`를 설정한다.
- [x] 개별 출력에 marker/result/error/sample/p95를 유지한다.
- [x] output만 맞고 assertion이 실패한 경우 성공으로 종료하지 않는다.

## 5. Architecture Notes

- [x] benchmark/test adapter만 변경하고 제품 계층은 변경하지 않는다.
- [x] 판정 함수는 성능 측정 I/O와 분리된 순수 contract다.
- [x] dependency는 benchmark entry -> contract 방향이다.
- [x] process exit와 console 출력은 benchmark 경계에만 둔다.
- [x] 판정 input/output을 immutable DTO로 정의한다.
- [x] 전역 mutable state와 환경 조회를 추가하지 않는다.

## 6. Configuration Rules

- [x] 300ms budget은 명시적 함수 인자로 전달한다.
- [x] 환경 변수를 읽지 않는다.
- [x] config singleton을 만들지 않는다.
- [x] process 중간 설정 삽입이 없다.
- [x] dynamic budget 변경 API를 만들지 않는다.
- [x] 테스트는 input DTO를 직접 생성한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] benchmark output은 release/development evidence이며 제품 로그가 아니다.
- [x] 문서 제목, 본문, query 원문과 path를 출력하지 않는다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다.
- [x] 활성화 조건을 추가하지 않는다.
- [x] 마스킹 대상 원문이 없다.
- [x] 보존 로그를 만들지 않는다.

### Development Log

- [x] query ID, count, boolean assertion과 duration만 출력한다.
- [x] production 앱 기본 실행에는 포함되지 않는다.
- [x] benchmark entry를 명시적으로 실행할 때만 출력한다.

## 8. State Machine Requirements

- [x] 독립 상태머신은 필요하지 않다.
- [x] measurement status는 `Passed | Failed` 명시적 결과다.
- [x] 숨겨진 boolean 조합 대신 failure code 목록으로 판정한다.
- [x] 외부 이벤트가 없다.
- [x] process exit는 aggregate 결과 뒤 한 번 결정한다.
- [x] terminal status는 Passed 또는 Failed다.
- [x] 판정 함수는 결정적이다.

## 9. TDD Plan

- [x] mismatch와 invalid measurement가 실패하는 테스트를 먼저 작성한다.
- [x] 순수 판정과 aggregate를 테스트 대상으로 한다.
- [x] 모든 assertion 성공을 테스트한다.
- [x] marker/result/error/p95/sample과 중복/빈 aggregate 실패를 각각 테스트한다.
- [x] 300ms 경계와 zero error 경계를 테스트한다.
- [x] 외부 의존성이 없다.
- [x] budget은 명시적 입력이다.
- [x] 로그 원문 부재를 output schema로 확인한다.
- [x] 새 상태 전이가 없다.
- [x] 최소 구현 후 benchmark main에 연결한다.
- [x] 중복 판정을 정리한다.

## 10. Implementation Checklist

- [x] 테스트를 먼저 작성한다.
- [x] RED를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 경계 의존성을 확인한다.
- [x] 제품 I/O가 추가되지 않았는지 확인한다.
- [x] budget 전달이 명시적인지 확인한다.
- [x] 제품 로그가 추가되지 않았는지 확인한다.
- [x] 명시적 결과 상태를 사용한다.
- [x] 판정 중복을 정리한다.
- [x] unit test와 실제 benchmark를 실행한다.

## 11. Validation Checklist

- [x] 세 기능이 완료되었다.
- [x] 테스트와 실제 benchmark가 통과한다.
- [x] RED 기록이 있다.
- [x] Domain/Usecase는 변경되지 않는다.
- [x] input/output이 명시적이다.
- [x] 환경 값을 재조회하지 않는다.
- [x] 전역 설정을 사용하지 않는다.
- [x] 로그 등급이 분리된다.
- [x] production Development Log가 없다.
- [x] 명시적 terminal result를 사용한다.
- [x] 이전 task와 변경 목적이 분리된다.

## 12. Completion Report

- [x] render measurement/aggregate/exit 계약을 구현하고 검색 fake를 실제 full-text port에 연결했다.
- [x] `query_render_benchmark_contract.ts`, `query_render_benchmark_contract_tests.ts`, `query_render_benchmark.ts`를 생성 또는 수정했다.
- [x] RED는 계약 모듈 부재로 실패했다. 최초 실제 실행은 검색 marker/result mismatch와 error 200을 검출해 exit 2를 반환했다. 수정 후 unit 5/5, desktop TypeScript 419/419, render benchmark 8/8, native benchmark 8/8이 통과했다.
- [x] marker/result/error/sample/p95/invalid input/empty/duplicate를 검증했다. render 검색 p95 1.43ms, native 검색 p95 74.26ms이며 모두 300ms 이내다.
- [x] native fixture 초기화가 약 9분 걸렸으며 이는 query p95가 아닌 benchmark 준비 효율 위험이다. 실제 packaged browser render 비용은 Phase 8에서 별도 측정해야 한다.
- [x] 다음 우선순위는 Phase 0의 conditional/variable action branch와 상태별 render callback coverage다.

## 13. Next Task Decision Hook

- [x] 최종 목표는 아직 달성되지 않았다.
- [ ] 도달 시 중지한다.
- [x] Phase 0 conditional action, 상태 fixture, current fingerprint와 packaged baseline이 남았다.
- [x] conditional/variable action branch와 상태별 callback coverage를 선택했다.
- [x] branch declaration, source occurrence audit, representative render validation의 세 기능으로 제한한다.
- [x] 테스트와 실제 render 검증을 포함한다.
- [x] `AGENTS.md`와 충돌하지 않는다.
- [x] 다음 번호는 `task004.md`다.
- [ ] 필요하면 다음 태스크를 생성한다.
- [ ] 즉시 실행한다.

## 14. Stop Conditions

- [ ] 계획 목표에 도달했다.
- [ ] 요구가 불명확하다.
- [ ] 외부 권한이 없다.
- [ ] `AGENTS.md` 충돌이 있다.
- [ ] 검증 환경이 없다.
- [ ] 구조 재설계가 필요하다.
- [ ] 사용자 결정이 필요하다.
