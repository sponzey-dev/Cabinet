# Task 063. Legacy existing profile migration과 packaged journey 증거

## 1. Task Purpose
- [x] 실제 legacy document store를 가진 existing profile을 current startup migration으로 전환한다.
- [x] migration된 기존 문서가 current query에서 안전한 제목/본문으로 유지됨을 검증한다.
- [x] 같은 profile에서 전체 packaged initial/restart journey를 통과시켜 upgraded profile DoD를 증명한다.

## 2. Current Context
- [x] Task062 clean profile package receipt는 당시 current build에서 Passed였다.
- [x] 기존 focused migration test만으로는 actual `.app` 업그레이드 UI journey를 증명할 수 없었다.
- [x] Task063 완료 시점의 source/app fingerprint를 새로 산출했다.

## 3. Scope
### Included
- [x] 명시적 packaged upgrade mode가 실행 전 legacy document fixture를 seed한다.
- [x] startup migration 뒤 legacy document current readback을 native boundary에서 fail-closed 검증한다.
- [x] upgraded profile initial/restart, strict output parsing과 current build receipt를 실행한다.

### Excluded
- [x] 사용자 일반 실행에서 fixture를 생성하지 않는다.
- [x] production UI에 migration test control을 노출하지 않는다.
- [x] corrupt/conflicting legacy profile은 기존 focused migration tests에 맡긴다.

## 4. Functional Units
### Functional Unit 1. Legacy seed boundary
- [x] 입력은 explicit temporary profile root다.
- [x] legacy version/pointer를 공식 authoring runtime 계약으로 생성한다.
- [x] invalid root와 create 실패는 성공 marker 없이 종료한다.

### Functional Unit 2. Startup migration readback
- [x] migration은 일반 startup composition 순서에서 실행한다.
- [x] upgrade mode completion은 legacy document의 current version/body/title readback을 확인한다.
- [x] readback 실패 시 package initial Passed를 출력하지 않는다.

### Functional Unit 3. Upgraded package receipt
- [x] upgrade initial output은 기존 workflow/accessibility 기준과 upgrade marker를 모두 충족한다.
- [x] 동일 profile restart는 attachment와 Canvas readback true를 충족한다.
- [x] 직접 검증된 10개 migration/package requirement만 current receipt에 매핑한다.

## 5. Architecture Notes
- [x] fixture seed와 filesystem은 native packaged test adapter 경계에 둔다.
- [x] migration/domain/usecase 계약을 우회해 파일 내용을 직접 조립하지 않는다.
- [x] 일반 app mode와 공통 domain/usecase 동작은 변경하지 않는다.

## 6. Configuration Rules
- [x] upgrade profile root는 process 시작 argument로 한 번만 받는다.
- [x] 실행 중 환경 변수나 설정을 재조회/변경하지 않는다.
- [x] 외부 설정 파일을 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 일반 제품 로그를 변경하지 않는다.
### Field Debug Log
- [x] 사용하지 않는다.
### Development Log
- [x] stdout에는 boolean marker/count/stable code만 기록하고 legacy body/path/ID는 기록하지 않는다.

## 8. State Machine Requirements
- [x] explicit upgrade stage가 seed, migration, readback과 initial completion 순서를 강제한다.
- [x] seed/migration/readback 실패에서 이후 성공 marker를 출력하지 않는다.

## 9. TDD Plan
- [x] upgrade mode와 legacy readback의 failing native test를 먼저 확인했다.
- [x] upgrade marker 누락/false를 거부하는 contract test를 작성했다.
- [x] renderer-owned semantic action 중복 측정과 controlled search submit 경합에 회귀 test를 추가했다.
- [x] 최소 구현 후 focused Rust/TS, actual package initial/restart를 실행했다.

## 10. Implementation Checklist
- [x] upgrade launch mode와 fixture seed를 구현했다.
- [x] completion readback과 safe marker를 구현했다.
- [x] strict upgrade evidence contract를 구현했다.
- [x] package를 재빌드하고 upgraded initial/restart를 실행했다.
- [x] current identity/receipt를 재산출했다.

## 11. Validation Checklist
- [x] seed 전 profile에는 authoritative migration marker가 없음을 단위 test에서 검증했다.
- [x] startup 후 authoritative current readback이 존재한다.
- [x] 기존 legacy 문서와 새 package workflow 문서가 current data로 유지된다.
- [x] clean mode에서는 fixture가 생성되지 않는다.
- [x] stdout/receipt에 path, body, internal ID가 없다.

## 12. Completion Report
- [x] Rust binary unit test 6/6와 native packaged contract 25/25가 통과했다.
- [x] focused TypeScript 32/32와 desktop TypeScript 전체 580/580이 통과했다.
- [x] actual upgraded package initial은 200 samples, p95 27ms, error 0, action 135, durable readback 61로 통과했다.
- [x] visual route viewport 30, renderer viewport 10, accessibility visible/named 179/179와 keyboard/focus 오류 0을 확인했다.
- [x] 동일 profile restart에서 attachment와 Canvas text durable readback이 모두 true였다.
- [x] current identity는 source 93 files, app artifacts 5개, source fingerprint `f26d68820f16e2a2610c616d30b6787f542e4e8b255ec5a18c4d2adf57db0723`, app fingerprint `c7e3bc217928c6cf1169c076ba53b2e10277da10f48cb082f756be7bc4821275`다.
- [x] 직접 관련 requirement 10개 receipt는 Passed 10, missing/stale/duplicate/failed/blocked/contradictory 0이다.
- [x] 남은 plan gap은 139개 전체 requirement의 구체적 current evidence coverage와 Rust workspace all-target 최종 gate다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표는 아직 도달하지 않았다.
- [x] 다음 우선순위는 기존 current test/journey와 139개 requirement 사이의 명시적 양방향 evidence mapping이다.
- [x] Task064를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] legacy fixture를 공식 runtime 계약으로 생성할 수 없다.
- [ ] migration과 package journey가 같은 profile에서 충돌한다.
- [ ] current query로 legacy durable readback을 검증할 수 없다.
