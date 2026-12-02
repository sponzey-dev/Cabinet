# Task 009. 문서 diff operation registry와 시작 유스케이스

## 1. Task Purpose

- [x] 검증된 diff target을 process-local registry에 등록하고 opaque operation token을 반환하는 시작 계약을 구현한다.
- [x] `.tasks/plan.md` Phase 1의 `TooLarge -> Accepted` background query 진입점에 기여한다.
- [x] 완료 후 outer adapter가 registry와 ID generator를 주입해 background 작업을 안전하게 수락할 수 있어야 한다.

## 2. Current Context

- [x] task007에서 diff operation ID와 상태머신을 구현했다.
- [x] task008에서 current-version/version-version을 검증된 `DocumentDiffQueryTarget`으로 추출하고 기존 compare 동작을 보존했다.
- [x] 아직 operation과 target을 함께 보관할 소비 계층 port와 Accepted 출력 계약이 없다.
- [x] 이번 태스크는 작업 수락까지만 구현하고 worker 실행, status, cancel, TTL/재시작 expiry는 후속으로 분리한다.

## 3. Scope

### Included

- [x] usecase 소비 계층 가까이에 process-local `DocumentDiffOperationRegistry` port와 entry 계약을 정의한다.
- [x] current-version/version-version 시작 입력을 target으로 검증하고 ID generator로 operation ID를 발급한다.
- [x] Accepted operation과 target을 원자적으로 registry에 생성하고 token/state/Product Log event를 반환한다.

### Excluded

- [x] 실제 thread/task 실행과 diff 계산을 포함하지 않는다.
- [x] status polling, cancel, TTL expiry, completed result 저장은 후속 태스크로 넘긴다.
- [x] cabinet-adapters/desktop command/UI 연결을 포함하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] registry entry가 `DocumentDiffOperation`과 `DocumentDiffQueryTarget`을 함께 보존하고 create 결과를 `Created/AlreadyExists`로 구분한다.
- [x] 입력은 Accepted operation과 typed target이고 출력은 create outcome 또는 typed registry error다.
- [x] usecase crate가 port를 소유하고 fake/outer adapter로 대체 가능하면 성공이다.
- [x] concrete map, mutex, thread, filesystem이 usecase에 포함되거나 raw target 문자열을 저장하면 실패다.

### Functional Unit 2

- [x] start usecase가 입력 검증, ID 생성, Accepted 생성, registry create 순서로 실행된다.
- [x] 입력은 current-version 또는 version-version raw adapter DTO이고 출력은 opaque operation ID, Accepted state, stable Product Log event다.
- [x] invalid target에서 ID/registry를 호출하지 않고 duplicate/storage 오류를 안정적으로 mapping하면 성공이다.
- [x] operation token에 document/version ID를 조합하거나 raw target을 로그 출력에 포함하면 실패다.

## 5. Architecture Notes

- [x] domain은 target과 operation 상태 규칙을 소유한다.
- [x] usecase는 명시적 입력/출력, ID generator port, registry port를 조합한다.
- [x] registry 구현과 process-local 동시성은 후속 outer adapter가 책임진다.
- [x] port는 소비 계층인 usecase module에 정의하고 구현체를 직접 참조하지 않는다.
- [x] adapter/infrastructure/desktop은 이번 태스크에서 변경하지 않는다.
- [x] 전역 registry, singleton ID generator, 숨겨진 I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] ID generator와 registry는 생성자/execute 인자로 명시적으로 전달한다.
- [x] TTL, capacity, worker 수 설정은 이번 태스크에서 정의하지 않는다.
- [x] runtime 중간 config 조회/변경을 추가하지 않는다.
- [x] 테스트는 환경 변수를 변경하지 않고 fake 객체를 직접 생성한다.
- [x] 로컬 기본 실행 요구사항을 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 출력은 `document.diff.background.accepted` event name만 제공한다.
- [x] usecase가 logger를 직접 호출하지 않고 adapter가 출력 event를 기록하게 한다.
- [x] raw workspace/document/version ID, title, body, diff line을 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 후속 진단은 scope/expiry가 있을 때 state와 size bucket만 기록해야 한다.
- [x] registry entry나 target dump를 금지한다.
- [x] operation token 원문을 debug log에 기록하지 않는다.

### Development Log

- [x] fake 호출 assertion으로 순서를 검증하고 runtime print를 추가하지 않는다.
- [x] production 기본 경로에 Development Log를 추가하지 않는다.
- [x] 테스트 실패 분석을 로그 구현으로 대체하지 않는다.

## 8. State Machine Requirements

- [x] start는 task007의 `Accepted` 초기 상태만 생성한다.
- [x] `Running/Completed/Cancelled/Expired/Failed` 전이는 이번 태스크에서 실행하지 않는다.
- [x] duplicate create를 상태 flag가 아니라 typed outcome으로 표현한다.
- [x] invalid target은 operation 생성 전 오류로 종료한다.
- [x] registry failure는 Accepted 성공으로 위장하지 않는다.
- [x] side effect 실행은 후속 worker adapter로 넘긴다.
- [x] 같은 fake 입력/ID가 같은 출력 상태를 반환하는지 테스트한다.

## 9. TDD Plan

- [x] current-version start 성공 실패 테스트를 먼저 작성한다.
- [x] version-version target 보존 테스트를 작성한다.
- [x] invalid target에서 ID generator와 registry가 호출되지 않는 테스트를 작성한다.
- [x] invalid generated ID와 ID generator failure 테스트를 작성한다.
- [x] duplicate와 registry unavailable 오류 mapping 테스트를 작성한다.
- [x] fake registry로 concrete 외부 의존성을 대체한다.
- [x] 설정/환경 조회 부재를 source scan으로 검증한다.
- [x] Product Log event에 raw ID/content가 없는지 assertion한다.
- [x] 실패 테스트 확인 후 최소 port와 usecase를 구현한다.
- [x] 통과 후 입력 target 변환 중복을 작은 private helper로 정리한다.

## 10. Implementation Checklist

- [x] usecase start operation 테스트를 먼저 작성한다.
- [x] module/type 부재로 실패하는지 확인한다.
- [x] registry entry/outcome/error/trait를 정의한다.
- [x] ID generator trait와 start input/output/error를 정의한다.
- [x] target 검증 후 ID 생성과 registry create를 구현한다.
- [x] duplicate/storage 오류를 stable code로 mapping한다.
- [x] concrete runtime/thread/filesystem을 추가하지 않는다.
- [x] raw ID/content 로그를 추가하지 않는다.
- [x] targeted rustfmt와 boundary source scan을 실행한다.
- [x] focused usecase 테스트와 관련 compare 회귀를 실행한다.

## 11. Validation Checklist

- [x] registry entry가 typed operation과 target만 보존한다.
- [x] invalid target은 ID/registry 호출 전에 거부된다.
- [x] Accepted state와 opaque token이 반환된다.
- [x] duplicate, ID failure, registry unavailable가 구분된다.
- [x] usecase가 concrete registry/thread/logger에 의존하지 않는다.
- [x] 외부 환경 값과 global mutable state가 없다.
- [x] Product Log event에 민감/원문 데이터가 없다.
- [x] task007 상태머신과 task008 target 계약을 우회하지 않는다.
- [x] 기능이 registry/start 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] usecase 소비 계층에 `DocumentDiffOperationRegistry`, typed entry, create outcome/error 계약을 정의했다.
- [x] current-version/version-version 입력을 먼저 target으로 검증하고 ID generator 뒤 registry create를 호출하는 start usecase를 구현했다.
- [x] 출력은 opaque operation ID, `Accepted` state, `document.diff.background.accepted` event name만 제공한다.
- [x] 생성 파일은 `crates/cabinet-usecases/src/document_diff_operation.rs`, start 테스트이며 `src/lib.rs`에 module export를 추가했다.
- [x] module 부재 컴파일 실패를 먼저 확인한 뒤 start focused 테스트 5개를 모두 통과시켰다.
- [x] domain operation 5개와 target 3개 테스트, usecase lib compile check, targeted rustfmt, boundary scan, `git diff --check`를 통과시켰다.
- [x] compare 회귀는 task008에서 7개 통과했고 재실행 시 macOS dyld 진입 지연이 재발해 잔류 프로세스를 종료했다. 소스/컴파일 오류는 없었다.
- [x] concrete runtime/thread/filesystem/logger/environment 의존이 없고 registry/ID generator가 명시적 인자로 전달됨을 확인했다.
- [x] 다음 태스크는 registry get/replace와 status/cancel 유스케이스만 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 아직 미달성임을 확인했다.
- [x] Phase 1 status/cancel/worker/result와 이후 Phase 2~8 목표가 남아 있으므로 루프를 계속한다.
- [x] 실제 start 결과를 바탕으로 registry status와 cancellation 계약을 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 status와 cancel의 기능 2개로 제한한다.
- [x] fake registry의 missing/conflict/unavailable 및 상태 전이 테스트를 포함한다.
- [x] `AGENTS.md` 계층/설정/로그/상태 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task010.md`로 결정했다.
- [x] task009 완료 후 task010을 생성한다.
- [x] task010 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] registry port가 usecase와 outer adapter 사이에 순환 의존성을 만들면 중지한다.
- [ ] focused usecase 테스트를 실행할 수 없으면 중지한다.
- [ ] 시작 단계에서 concrete thread/runtime이 필수이면 중지하고 범위를 재설계한다.
- [ ] AGENTS의 계층/설정/로그 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한, 비밀값 또는 현재 범위 밖 플랫폼 결정이 필요하면 중지한다.

