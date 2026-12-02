# Task 006. Current Viewport Visual Evidence 결속

## 1. Task Purpose

- [x] 현재 source/app의 메뉴별 viewport와 Graph/Canvas 시각 상태를 fail-closed evidence로 검증한다.
- [x] `.tasks/plan.md` Phase 0의 route screenshot, focus/visibility와 Phase 8의 viewport/nonblank pixel 계약에 기여한다.
- [x] 완료 후 stale screenshot, blank renderer 또는 잘린 핵심 action을 Phase 0 통과 증거로 인정하지 않아야 한다.

## 2. Current Context

- [x] task005에서 실제 packaged initial/restart journey를 current source/app/profile fingerprint와 결속했다.
- [x] 정적 CSS 계약과 React render 테스트는 존재하지만 실제 viewport screenshot/pixel 증거를 대체하지 않는다.
- [x] 현재 지원 viewport는 1440x900, 1180x800, 960x720, 760x640이며 200% text zoom을 별도로 검증해야 한다.
- [x] Graph와 Canvas는 renderer 또는 viewport surface가 비어 있지 않고 핵심 toolbar가 보여야 한다.

## 3. Scope

### Included

- [x] viewport별 shell/action geometry, clipping과 overlap을 측정하는 순수 evidence 계약을 추가한다.
- [x] Graph/Canvas의 nonblank pixel 또는 의미 있는 렌더 surface 증거 계약을 추가한다.
- [x] screenshot artifact digest와 source/app fingerprint를 하나의 immutable receipt로 결속한다.

### Excluded

- [x] UI 시각 디자인 자체의 대규모 변경은 포함하지 않는다.
- [x] Graph/Canvas domain mutation 기능은 변경하지 않는다.
- [x] 새 실행 shell script를 추가하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] viewport 측정 DTO를 입력받아 지원 크기, body overflow, visible action clipping/overlap과 focus target을 검증한다.
- [x] 입력은 viewport, zoom, route, visible action rectangles와 shell bounds이며 출력은 sanitized route receipt다.
- [x] 네 viewport와 200% zoom에서 모든 필수 action이 viewport/shell 내부이고 상호 겹치지 않으면 성공한다.
- [x] 누락 viewport, 비정상 geometry, clipped/overlapped action 또는 focus target 부재는 stable code로 실패한다.

### Functional Unit 2

- [x] Graph와 Canvas pixel/render 측정 DTO를 검증한다.
- [x] 입력은 route, canvas bounds, sampled pixel count, non-background pixel count와 semantic fallback count다.
- [x] route별 non-background pixel과 semantic fallback이 모두 양수이며 canvas bounds가 viewport 안에 있을 때 성공한다.
- [x] blank canvas, zero sample, viewport 밖 surface와 unsafe label evidence는 실패한다.

### Functional Unit 3

- [x] screenshot digest, source/app fingerprint와 측정 receipt를 immutable visual evidence로 결합한다.
- [x] 입력에는 hash만 포함하고 screenshot bytes, 절대 path와 사용자 본문은 포함하지 않는다.
- [x] 모든 route/viewport 집합이 완전하고 hash가 현재 SHA-256 형식일 때 Passed를 반환한다.
- [x] stale/missing/duplicate receipt는 실패한다.

## 5. Architecture Notes

- [x] 변경 계층은 test/release adapter와 순수 evidence contract로 제한한다.
- [x] Domain과 Usecase는 변경하지 않는다.
- [x] browser/OS screenshot I/O는 adapter가 수행하고 contract는 측정 DTO만 받는다.
- [x] screenshot bytes와 filesystem path는 evidence contract로 전달하지 않는다.
- [x] hash, pixel sampler와 viewport collector 경계를 명시한다.
- [x] 전역 상태, 숨겨진 I/O와 환경 조회를 사용하지 않는다.

## 6. Configuration Rules

- [x] 지원 viewport와 zoom은 명시적 immutable policy로 전달한다.
- [x] 환경 값은 읽지 않는다.
- [x] source/app hash는 task005와 같은 명시적 입력 계약을 사용한다.
- [x] 측정 중 runtime 설정을 변경하지 않는다.
- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 테스트는 측정 DTO와 policy를 직접 생성한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] screenshot path와 사용자 원문을 기록하지 않는다.
- [x] 제품 실행 결과를 visual test log로 오인하지 않는다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다.
- [x] 활성화 조건이 없다.
- [x] 사용자 데이터 마스킹 문제를 만들지 않는다.
- [x] 보존 로그가 없다.

### Development Log

- [x] route, viewport, zoom, pixel/count, stable code와 hash만 허용한다.
- [x] production 기본 실행에 포함하지 않는다.
- [x] 임시 screenshot은 검증 종료 후 제품 데이터로 보존하지 않는다.

## 8. State Machine Requirements

- [x] 새 제품 상태머신은 없다.
- [x] visual collection은 `Collecting -> Measuring -> Validating -> Complete | Failed` 순서로 취급한다.
- [x] route별 실패를 boolean으로 덮지 않는다.
- [x] Graph/Canvas renderer Ready 이전 screenshot은 인정하지 않는다.
- [x] current fingerprint guard를 적용한다.
- [x] terminal result는 Passed 또는 stable failure다.
- [x] contract 전이는 순수 함수로 테스트한다.

## 9. TDD Plan

- [x] 누락 viewport, clipping, overlap, blank pixel과 stale hash fixture를 먼저 작성한다.
- [x] viewport와 renderer evidence 계약을 테스트한다.
- [x] 네 기본 viewport와 200% zoom 성공 fixture를 테스트한다.
- [x] 잘못된 geometry, duplicate route/viewport와 invalid digest를 테스트한다.
- [x] canvas 경계와 최소 non-background pixel 경계를 테스트한다.
- [x] browser/OS collector는 contract test에서 test double로 대체한다.
- [x] 설정은 immutable policy 인자다.
- [x] evidence에 민감 field가 없는지 검증한다.
- [x] collection 순서와 current fingerprint guard를 검증한다.
- [x] 최소 구현을 작성한다.
- [x] geometry/hash 검증 중복을 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인했다: 계약 모듈 부재로 `ERR_MODULE_NOT_FOUND`가 발생했다.
- [x] 최소 구현을 작성한다.
- [x] test/release 경계만 변경됐는지 확인한다.
- [x] screenshot I/O가 contract 밖에 있는지 확인한다.
- [x] policy와 hash가 명시적으로 전달되는지 확인한다.
- [x] 제품 로그가 추가되지 않았는지 확인한다.
- [x] collection terminal과 fingerprint guard를 구현한다.
- [x] 중복과 구조 문제를 정리한다.
- [x] unit, 전체 desktop test와 실제 viewport 검증을 실행한다.
  - [x] focused visual/packaged unit, 전체 desktop TypeScript 446/446를 실행했다.
  - [x] macOS Tauri 내부 수집기로 6 route x 5 viewport screenshot 30개와 Graph/Canvas renderer receipt 10개를 수집했다.
  - [x] Rust library 18/18과 packaged UI smoke contract 24/24가 통과했다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 실행 가능한 관련 unit test가 모두 통과한다.
- [x] RED를 기록했다.
- [x] Domain이 외부 framework에 의존하지 않는다.
- [x] contract가 명시적 입력과 출력을 가진다.
- [x] 환경 값을 runtime에서 조회하지 않는다.
- [x] 전역 설정이 없다.
- [x] 로그 3단계 정책을 지킨다.
- [x] Development Log가 production 기본 동작에 없다.
- [x] visual collection terminal 상태가 명시적이다.
- [x] task005 기능과 visual evidence 변경이 분리됐다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] 변경: route/viewport geometry, renderer pixel과 complete-set fingerprint evidence의 fail-closed 계약을 추가했다.
- [x] 파일: visual contract/collector, packaged smoke, Tauri capture boundary, shared shell CSS와 대응 테스트를 생성 또는 수정했다.
- [x] 테스트: 전체 로컬 desktop TypeScript 446/446, Rust library 18/18, packaged smoke contract 24/24, `cargo check/build`가 통과했다.
- [x] 실제 viewport 결과: route/viewport 30개, renderer 10개, artifact 40개, screenshot 30개가 통과했다.
- [x] evidence: screenshot aggregate `67e02b39b9af0e7ac9dfd59e4b41509be22845f352592ced59cf36028e3868bf`, source `eebe9fa26a80601f9cff515d2046ef4688ffb26d0927d5bb54506cbc2db80fff`, app `41b0af7f357c1bf714b521425c70b102dab0f0e3b9be8457838e77fca4e9a09e`다.
- [x] 검증 과정에서 shell viewport overflow, 1180px Canvas toolbar clipping, 760px Graph/Canvas renderer clipping과 synchronous native capture blank/hang을 수정했다.
- [x] 전체 Rust package test는 별도 통합 test process가 dyld 시작에서 정지하여 종료했으며, 변경 경계의 Rust tests와 `cargo check/build`로 대체 검증했다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` Phase 0의 actual visual receipt 요구에 도달했다.
- [x] Phase 1의 가장 우선 NAV/Search 태스크를 정의한다.
- [x] 남은 목표는 Search query/return context와 route state를 명시적으로 결속하는 것이다.
- [x] 다음 태스크를 기능 2~3개로 제한한다.
- [x] 테스트와 검증을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는다.
- [x] 다음 태스크 번호를 `task007.md`로 결정한다.
- [x] 실제 visual blocker가 해소됐다.
- [x] 다음 실행은 Phase 1 Search navigation context부터 시작한다.

## 14. Stop Conditions

- [ ] 계획의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하다.
- [ ] 외부 정보나 권한이 없다.
- [ ] `AGENTS.md`와 충돌한다.
- [ ] 실제 viewport를 측정할 Browser 또는 desktop visual-control 실행 환경이 없다.
- [ ] 코드베이스 구조가 계획과 크게 다르다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 생겼다.
