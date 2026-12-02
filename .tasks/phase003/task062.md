# Task 062. Current build identity 기반 clean package receipt

## 1. Task Purpose
- [x] 현재 bundler source와 app artifact를 하나의 immutable build identity로 동결한다.
- [x] 동일 build의 macOS `.app`에서 clean initial/restart journey를 실행한다.
- [x] actual stdout을 strict parser에 통과시켜 현재 fingerprint의 path-free package receipt를 생성한다.

## 2. Current Context
- [x] Task060 actual clean initial/restart가 통과했으나 이후 evidence contract source가 변경됐다.
- [x] Task061은 attachment와 Canvas restart evidence를 모두 필수화했다.
- [x] 기존 source/app/build identity와 package receipt 값은 현재 build에 대해 재산출해야 한다.
- [x] package receipt는 전체 139개 요구사항을 임의로 증명하지 않고 package journey가 직접 검증한 subset만 다룬다.

## 3. Scope
### Included
- [x] asset builder가 반환한 repository-relative source manifest와 dist 및 actual `.app` artifact의 fingerprint를 계산한다.
- [x] isolated target에 현재 macOS debug `.app`을 만들고 새 temporary profile로 initial/restart를 실행한다.
- [x] package 직접 검증 requirement subset의 Passed receipt와 safe summary를 생성한다.

### Excluded
- [x] 전체 requirement catalog를 package 한 번에 매핑하지 않는다.
- [x] upgraded existing profile, query benchmark와 visual 별도 batch는 후속 task로 넘긴다.
- [x] profile path, stdout, 문서/첨부 원문, 내부 ID를 receipt에 저장하지 않는다.

## 4. Functional Units
### Functional Unit 1. Exact build identity
- [x] 입력은 builder source path/content와 dist/package artifact digest/bytes다.
- [x] 출력은 source/app/combined SHA-256과 count만 포함한다.
- [x] artifact 누락, source 중복과 invalid digest는 기존 contract가 거부한다.

### Functional Unit 2. Clean package execution
- [x] 새 profile에서 initial journey를 실행하고 exit 0 및 strict workflow/accessibility marker를 요구한다.
- [x] 같은 profile로 restart journey를 실행하고 attachment와 Canvas durable readback true를 요구한다.
- [x] initial과 restart에 같은 opaque profile execution fingerprint를 사용한다.

### Functional Unit 3. Package receipt
- [x] build identity, profile fingerprint, actual process 결과를 existing harness에 전달한다.
- [x] receipt는 package journey가 실제 검증한 requirement subset에 exact record 하나씩을 가진다.
- [x] status, count, p95, action/readback/accessibility와 두 restart boolean만 safe summary로 기록한다.

## 5. Architecture Notes
- [x] filesystem/process/crypto는 이번 release evidence 실행 경계에서만 사용한다.
- [x] fingerprint, parser, mapper, receipt 순수 계약을 우회하지 않는다.
- [x] 제품 runtime은 변경하지 않고 packaged smoke native window focus 경계만 보강했다.

## 6. Configuration Rules
- [x] 환경 변수는 process 시작 시 isolated Cargo target 지정에만 사용하고 앱 내부에서 재조회하지 않는다.
- [x] profile, budget, timestamp, source paths와 expected artifacts는 실행 시작 시 확정한다.
- [x] 외부 설정 파일을 제품 필수 조건으로 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 변경하지 않는다.
### Field Debug Log
- [x] 변경하지 않는다.
### Development Log
- [x] console summary는 digest/count/status/stable marker만 포함한다.
- [x] profile path와 raw stdout은 temporary 실행 경계 밖으로 내보내지 않는다.

## 8. State Machine Requirements
- [x] `BuildReady -> InitialPassed -> RestartPassed -> ReceiptPassed` 순서만 허용한다.
- [x] 최초 focus 실패 run에서는 receipt를 생성하지 않았고 성공 재실행 뒤에만 생성했다.

## 9. TDD Plan
- [x] build identity, package parser, receipt의 missing/stale/non-zero tests는 기존 focused suite에 존재한다.
- [x] Task061의 새 Canvas marker fixture를 포함한 focused suite를 다시 통과시킨다.
- [x] actual package run 결과를 strict parser/harness로 검증한다.

## 10. Implementation Checklist
- [x] desktop assets와 current identity를 생성했다.
- [x] isolated macOS app package를 생성했다.
- [x] clean profile initial과 동일 profile restart를 실행했다.
- [x] profile fingerprint와 package receipt를 생성했다.
- [x] focused evidence tests와 native focus policy tests를 실행했다.

## 11. Validation Checklist
- [x] identity의 source/app fingerprint가 actual current build에서 생성됐다.
- [x] initial/restart는 동일 profile과 동일 app artifact를 사용한다.
- [x] p95 300ms, error 0, accessibility 200%, named=visible과 두 restart readback true가 검증됐다.
- [x] receipt에 stdout/path/ID/user content가 없다.
- [x] 직접 검증 근거가 명확한 requirement 7개만 Passed로 매핑했다.

## 12. Completion Report
- [x] source fingerprint `1564ea00ad9aad9d5fc02f59c7000ac728c274d08a4fd1e815cd00167fde62fc`, source 93개를 기록했다.
- [x] app fingerprint `04a77a21db16a2c65ce2f6c8e7641f6026c4dbfa3c9c23c9fdec0474132f8a68`, dist/native package artifact 5개, 44,801,526 bytes를 기록했다.
- [x] combined identity `80ae57f87de9bb3c95ab0bfd4ea2e3e6475d660cb4960cd1c14f7b988c687e3d`를 기록했다.
- [x] initial은 p95 22ms, action 135, durable readback 61, visible/named control 172/172, error 0으로 통과했다.
- [x] restart는 attachment/Canvas readback true와 error 0으로 통과했다.
- [x] exact subset receipt는 7/7 Passed이며 missing/stale/duplicate/failed/blocked/contradictory가 모두 0이다.
- [x] 최초 background focus 실패를 재현한 뒤 smoke mode에서만 native window focus를 요청하도록 TDD로 보강했다. Rust bin tests 5/5가 통과했다.

## 13. Next Task Decision Hook
- [x] clean과 별개인 actual legacy upgraded profile이 더 높은 DoD gap임을 확인했다.
- [x] Task063을 legacy profile migration과 package readback 증거로 선택한다.

## 14. Stop Conditions
- [x] focus 보강 후 current package build와 clean journey가 통과했다.
- [x] actual output이 strict parser 계약과 일치했다.
- [x] package requirement subset 7개를 plan의 직접 교차 검증 기준으로 식별했다.
