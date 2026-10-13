# Task 035. Local update revision runtime and stale restart flow

## 1. Task Purpose

- [x] update revision usecase를 local version/pointer/journal adapters에 조립하는 runtime 경계를 제공한다.
- [x] `.tasks/plan.md` Phase 2의 update attachment preservation, restart retry, stale expected-current 무변경 계약을 실제 store에서 증명한다.
- [x] 완료 후 desktop transport가 create와 update authoritative runtime을 선택해 호출할 기반이 준비되어야 한다.

## 2. Current Context

- [x] task034는 fake snapshot/commit 경계에서 update semantics를 검증했다.
- [x] task033의 create runtime은 local root convention과 guarded commit 조립 방식을 제공한다.
- [x] update는 snapshot reader, allocator reader, mutable version writer를 독립 handle로 조립해야 한다.
- [x] projection과 desktop command는 아직 authoritative runtime에 연결되지 않았다.

## 3. Scope

### Included

- [x] app-data root/body policy 기반 local update runtime을 구현한다.
- [x] known attachment seed를 update하고 revision 2 snapshot/history/pointer를 readback한다.
- [x] restart replay와 stale expected-current conflict 뒤 durable state 불변을 검증한다.

### Excluded

- [x] desktop command와 UI를 변경하지 않는다.
- [x] current/title/search/link/graph projection을 갱신하지 않는다.
- [x] create/update runtime 공통 리팩터링은 수행하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] runtime은 snapshot reader, allocator reader, pointer reader, guarded commit writer, journal을 명시적으로 조립한다.
- [x] create runtime과 같은 version/pointer/journal root constants를 사용한다.
- [x] input/output/error는 update usecase typed contract를 그대로 노출한다.
- [x] environment/global configuration을 조회하지 않는다.

### Functional Unit 2

- [x] revision 1 known attachment seed에서 update는 revision 2와 동일 attachment references를 저장한다.
- [x] restart same operation은 revision 2를 replay하고 history를 늘리지 않는다.
- [x] stale expected version의 새 operation은 typed conflict이고 pointer/history/body를 변경하지 않는다.
- [x] missing expected snapshot은 NotFound이며 journal/commit store를 변경하지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 local adapter composition과 integration tests다.
- [x] runtime은 update usecase orchestration을 재구현하지 않는다.
- [x] cloned local handles는 같은 durable root를 읽고 guarded commit만 mutable publish를 수행한다.
- [x] filesystem I/O는 concrete adapters에만 있다.
- [x] attachment bytes는 복제하지 않고 references만 version snapshot에 저장한다.
- [x] create/update runtime 공통화는 동작 검증 뒤 별도 Tidy First task로 평가한다.

## 6. Configuration Rules

- [x] app-data root와 body policy만 constructor에서 받는다.
- [x] store 하위 경로는 create runtime constants를 재사용한다.
- [x] 환경 변수, 외부 설정 파일, runtime mutation을 추가하지 않는다.
- [x] clean local defaults로 동작한다.
- [x] 테스트는 동일 root 재생성으로 restart를 표현한다.
- [x] 수동 migration이나 외부 service를 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 새 Product Log를 추가하지 않는다.
- [x] typed outcome/error를 상위 경계에 보존한다.
- [x] body/attachment label/internal ID를 출력하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 revision mismatch count만 허용한다.
- [x] 기본 비활성 정책을 유지한다.
- [x] local path 원문을 기록하지 않는다.

### Development Log

- [x] durable readback assertion으로 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] generic mutation state와 journal terminal semantics를 재사용한다.
- [x] fresh update는 revision 1 -> revision 2로 primary commit한다.
- [x] restart retry는 Committed terminal result를 replay한다.
- [x] stale expected-current는 pre-primary Conflict로 끝나고 durable state를 변경하지 않는다.
- [x] post-primary failure는 RecoveryRequired를 유지한다.
- [x] 별도 boolean progress state를 추가하지 않는다.

## 9. TDD Plan

- [x] known attachment update local E2E를 먼저 작성한다.
- [x] restart replay history 무중복 테스트를 작성한다.
- [x] stale expected-current pointer/history/body 불변 테스트를 작성한다.
- [x] missing snapshot no-write 테스트를 작성한다.
- [x] actual local version/pointer/journal adapters를 사용한다.
- [x] RED 후 최소 runtime composition을 구현한다.
- [x] create runtime/local recovery 회귀를 실행한다.
- [x] source boundary와 diff 검증을 실행한다.
- [x] temp root를 종료 시 정리한다.
- [x] 공통화는 이번 기능 변경에 섞지 않는다.

## 10. Implementation Checklist

- [x] local update runtime tests를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] runtime struct/new/execute를 구현한다.
- [x] shared root constants와 cloned handles를 조립한다.
- [x] known attachment update를 통과시킨다.
- [x] restart replay를 통과시킨다.
- [x] stale/no-write를 통과시킨다.
- [x] missing snapshot을 통과시킨다.
- [x] rustfmt/회귀/diff 검증을 실행한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] update 결과가 revision 2다.
- [x] pointer/history/snapshot이 revision 2에 일치한다.
- [x] known attachment references가 보존된다.
- [x] restart replay가 history를 중복 생성하지 않는다.
- [x] stale update가 pointer/history/body를 변경하지 않는다.
- [x] missing expected snapshot이 NotFound다.
- [x] journal terminal result가 restart 후 유지된다.
- [x] runtime에 env/global singleton이 없다.
- [x] create runtime 동작이 유지된다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] `LocalUpdateDocumentRevisionRuntime`이 local version/pointer/journal adapter와 guarded commit writer를 조립하고 typed update usecase 결과를 그대로 반환하게 구현했다.
- [x] `crates/cabinet-adapters/src/local_update_document_revision_runtime.rs`, `crates/cabinet-adapters/tests/local_update_document_revision_runtime_tests.rs`, adapter module export를 생성·수정했다.
- [x] RED는 runtime module 부재로 확인했고, GREEN은 `cargo test -p cabinet-adapters --test local_update_document_revision_runtime_tests` 2개 통과로 확인했다. usecase 회귀 20개, local runtime/recovery 회귀 9개, adapter library check도 통과했다.
- [x] revision 1의 `Known` attachment references가 revision 2에 동일하게 보존되고, restart replay 뒤 history가 2개로 유지되며, stale/missing 요청 뒤 pointer/history/body가 바뀌지 않음을 durable readback으로 확인했다.
- [x] 잔여 위험은 desktop authoring transport가 구형 runtime을 사용하고 `authoring-current` 투영이 authoritative version commit과 분리되어 있다는 점이다. create/update runtime 조립 중복은 동작 변경과 분리한 후속 Tidy First 대상으로 남겼다.
- [x] 후속 태스크는 UI 연결 전에 revision-guarded current document projection 계약과 local adapter를 정의·검증하는 범위로 제한한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] create/update commit 뒤 필요한 공통 projection 요청 계약을 평가했다.
- [x] 다음 기능을 projection record, revision guard, local persistence의 3개 단위로 제한했다.
- [x] authoritative readback과 projection revision guard를 우선한다.
- [x] UI 연결 전에 current projection 일관성을 확보한다.
- [x] `AGENTS.md`의 의존 방향, 경계 I/O, TDD 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task036.md`로 결정했다.
- [x] task035 완료 후 task036을 생성했다.
- [x] task036 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] attachment state가 local restart 후 보존되지 않으면 중지한다.
- [ ] stale update가 durable state를 변경하면 중지한다.
- [ ] create/update root contract가 호환되지 않으면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
