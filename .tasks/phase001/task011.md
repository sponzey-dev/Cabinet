# Task 011. Typed target 문서 diff executor 추출

## 1. Task Purpose

- [x] 검증된 `DocumentDiffQueryTarget`에서 snapshot을 읽고 diff를 계산하는 공통 executor를 기존 synchronous compare에서 추출한다.
- [x] `.tasks/plan.md` Phase 1의 sync/background 공통 diff engine과 Tidy First 원칙에 기여한다.
- [x] 완료 후 synchronous compare와 후속 background worker가 같은 로딩/계산 경로를 재사용할 수 있어야 한다.

## 2. Current Context

- [x] task010에서 operation status/cancel 계약을 구현했다.
- [x] 기존 compare는 typed target 변환 뒤에도 repository/version load와 diff 계산을 execute 내부에서 직접 수행한다.
- [x] background worker가 이 코드를 재사용할 public typed executor가 없어 그대로 구현하면 조회/error mapping이 중복된다.
- [x] 이번 태스크는 구조 정리만 수행하고 worker, registry result, operation state는 변경하지 않는다.

## 3. Scope

### Included

- [x] typed target과 injected `DocumentLineDiffService`를 사용하는 공통 executor 입력/출력/error 계약을 정의한다.
- [x] current-version/version-version의 snapshot load와 `DiffComputation` 반환을 공통 executor로 이동한다.
- [x] 기존 `CompareDocumentVersionsUsecase`가 input 변환 후 executor에 위임하고 public 결과/error를 그대로 유지한다.

### Excluded

- [x] background worker와 operation transition을 구현하지 않는다.
- [x] diff policy 기본값, hunk/title 결과, repository port를 변경하지 않는다.
- [x] adapter/desktop/UI를 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] typed executor가 target variant에 맞는 current/version snapshot만 읽고 history를 조회하지 않는다.
- [x] 입력은 typed target, document/version ports이고 출력은 `DiffComputation` 또는 typed load error다.
- [x] current-version은 1+1회, version-version은 0+2회 조회하고 같은 diff service 결과를 반환하면 성공이다.
- [x] raw ID parsing, history scan, repository write가 executor에 들어오면 실패다.

### Functional Unit 2

- [x] 기존 compare가 input-to-target 변환과 executor 결과 mapping만 수행한다.
- [x] 기존 public 입력/출력/error code와 retryable 정책은 변하지 않는다.
- [x] 기존 7개 compare 테스트와 new executor 계약 테스트가 통과하면 성공이다.
- [x] worker 기능, 새 로그/설정/상태가 섞이면 실패다.

## 5. Architecture Notes

- [x] domain target과 usecase diff service만 안쪽 계산 계약으로 사용한다.
- [x] executor는 repository/version port에만 의존한다.
- [x] adapter/infrastructure 구현 타입을 import하지 않는다.
- [x] synchronous compare와 후속 worker는 executor를 조합하는 바깥 usecase다.
- [x] mapper/error mapping은 usecase 경계에 유지한다.
- [x] 전역 상태와 숨겨진 I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] diff policy는 생성 시 주입된 `DocumentLineDiffService`에만 존재한다.
- [x] sync/background policy 선택은 후속 composition이 담당한다.
- [x] runtime 중간 policy 변경을 허용하지 않는다.
- [x] 테스트는 명시적 service/policy 객체를 생성한다.
- [x] 로컬 기본 설정 요구사항을 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 정상 snapshot load/diff 계산 로그를 추가하지 않는다.
- [x] raw ID/body/diff line을 기록하지 않는다.
- [x] 기존 error code만 유지한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] target/snapshot dump를 금지한다.
- [x] 활성화 scope/expiry 정책을 변경하지 않는다.
- [x] 성능 진단은 후속 adapter의 bucket 정보로 제한한다.

### Development Log

- [x] fake port 호출 assertion으로 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] executor는 순수 query orchestration이므로 상태머신이 필요하지 않다.
- [x] `DiffComputation::Complete/TooLarge`를 그대로 반환한다.
- [x] operation 상태머신을 변경하지 않는다.
- [x] target variant는 enum으로 유지한다.
- [x] missing/storage failure를 상태 flag로 저장하지 않는다.
- [x] repository side effect는 read-only로 제한한다.
- [x] 같은 snapshot/service 입력은 같은 diff 결과를 반환한다.

## 9. TDD Plan

- [x] typed current-version executor 실패 테스트를 먼저 작성한다.
- [x] typed version-version executor와 조회 횟수 테스트를 작성한다.
- [x] missing current/version과 storage error mapping 테스트를 작성한다.
- [x] explicit large policy의 TooLarge 반환 테스트를 작성한다.
- [x] 기존 compare 7개 회귀를 유지한다.
- [x] fake ports로 외부 의존성을 대체한다.
- [x] history/write가 호출되지 않음을 assertion한다.
- [x] 설정/로그/상태 추가 부재를 source scan으로 확인한다.
- [x] 실패 확인 후 최소 executor를 구현한다.
- [x] 통과 후 compare 내부 중복 load 코드를 제거한다.

## 10. Implementation Checklist

- [x] typed executor 테스트를 먼저 작성한다.
- [x] API 부재로 실패하는지 확인한다.
- [x] executor output/error/usecase를 최소 구현한다.
- [x] current-version/version-version load를 이동한다.
- [x] existing compare를 executor에 위임한다.
- [x] public compare 결과/error를 유지한다.
- [x] adapter/infrastructure/환경 설정을 변경하지 않는다.
- [x] raw ID/content 로그를 추가하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] focused executor/compare/preview 회귀를 실행한다.

## 11. Validation Checklist

- [x] executor는 typed target만 받는다.
- [x] current/version 조회 횟수와 history 미사용이 고정됐다.
- [x] repository write가 없다.
- [x] Complete/TooLarge가 손실 없이 반환된다.
- [x] 기존 compare public 동작과 error code가 유지된다.
- [x] concrete adapter/runtime 의존이 없다.
- [x] 환경/global mutable 상태와 raw content 로그가 없다.
- [x] worker 기능이 섞이지 않았다.
- [x] Tidy First 변경으로 독립 리뷰 가능하다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] `ExecuteDocumentDiffQueryUsecase`를 추가해 typed target의 snapshot load와 diff 계산을 공통 경계로 추출했다.
- [x] current-version은 current 1회/version 1회, version-version은 current 0회/version 2회만 조회하고 history/write를 사용하지 않는다.
- [x] explicit diff service를 주입할 수 있고 `DiffComputation::Complete/TooLarge`를 손실 없이 반환한다.
- [x] 기존 compare는 raw input을 target으로 변환한 뒤 executor 결과를 기존 output/error로 mapping한다.
- [x] 생성 파일은 usecase executor module과 계약 테스트이며 `src/lib.rs`, document compare 구현을 수정했다.
- [x] module 부재 컴파일 실패를 먼저 확인한 뒤 executor 4개, compare 7개, preview 3개 테스트를 통과시켰다.
- [x] usecase lib compile check, targeted rustfmt, boundary scan, `git diff --check`를 통과시켰다.
- [x] public compare error code/retryable 정책과 repository 호출 계약이 유지됐음을 검증했다.
- [x] 다음 태스크는 operation entry 결과 payload와 worker 상태 전이/원자적 결과 교체를 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 아직 미달성임을 확인했다.
- [x] Phase 1 worker/result/adapter와 이후 Phase 2~8 목표가 남아 있으므로 루프를 계속한다.
- [x] typed executor를 사용하는 worker와 atomic result state를 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 result payload, worker success, worker failure/race의 기능 3개로 제한한다.
- [x] fake registry/repositories의 상태 전이와 conflict 테스트를 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task012.md`로 결정했다.
- [x] task011 완료 후 task012를 생성한다.
- [x] task012 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] executor 추출이 public compare 동작을 변경해야 하면 중지한다.
- [ ] focused 테스트를 실행할 수 없으면 중지한다.
- [ ] typed target만으로 조회를 표현할 수 없으면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.

