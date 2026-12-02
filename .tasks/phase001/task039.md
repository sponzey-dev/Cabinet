# Task 039. Create revision current projection and replay recovery

## 1. Task Purpose

- [x] local create revision primary commit 뒤 full committed record를 current document projection에 게시한다.
- [x] client가 path/version/snapshot identity를 생성하지 않아도 내부 deterministic path와 metadata로 UI current read model을 완성한다.
- [x] projection 실패 뒤 같은 operation 재시도로 중복 revision 없이 복구되는 흐름을 검증한다.

## 2. Current Context

- [x] task038은 full committed record direct reader를 제공한다.
- [x] task037은 authoritative pointer와 revision을 guard하는 local current projection writer를 제공한다.
- [x] `LocalCreateDocumentRevisionRuntime`은 현재 primary commit까지만 수행해 `authoring-current`를 생성하지 않는다.
- [x] create input에는 path가 없으며 사용자에게 파일명/path를 노출하지 않는 제품 계약을 유지해야 한다.

## 3. Scope

### Included

- [x] create input의 workspace/document identity를 runtime projection 단계에서 안전하게 재사용할 read-only accessor를 제공한다.
- [x] document ID의 SHA-256 기반 고정 길이 hidden Markdown path를 local runtime 내부에서 생성한다.
- [x] commit/replay 후 record read와 projection을 수행하고 실패를 `RecoveryRequired`로 반환한다.

### Excluded

- [x] update runtime projection은 후속 태스크로 넘긴다.
- [x] desktop command DTO와 React controller를 변경하지 않는다.
- [x] search/link/graph/attachment fanout을 실행하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] create input accessor는 workspace/document raw input을 immutable reference로만 제공한다.
- [x] runtime은 usecase 실행 전 typed workspace/document identity를 검증한다.
- [x] invalid input은 primary commit과 projection write 전에 `InvalidInput`이다.
- [x] input accessor가 body/author/summary를 로그 또는 UI에 노출하지 않는다.

### Functional Unit 2

- [x] hidden path는 normalized document ID bytes의 SHA-256을 사용해 `notes/<64 lowercase hex>.md`로 생성한다.
- [x] 같은 document ID는 restart 후 같은 path를 얻는다.
- [x] path는 filesystem adapter 내부 concern이며 usecase/domain에 hash library를 누출하지 않는다.
- [x] raw document ID가 filename에 포함되지 않는다.

### Functional Unit 3

- [x] fresh/replayed commit output의 version ID로 full record를 direct read한다.
- [x] projection usecase가 current title/body/path/version/revision을 게시한다.
- [x] record missing/corrupt/storage 또는 projection 실패는 primary commit을 되돌리지 않고 `RecoveryRequired`다.
- [x] 같은 operation retry는 기존 revision을 replay하고 projection을 다시 시도해 성공할 수 있다.

## 5. Architecture Notes

- [x] 변경 계층은 create usecase DTO accessor와 local adapter composition/test다.
- [x] create business rule과 metadata generation은 기존 usecase에 유지한다.
- [x] hash/path/filesystem/record reader/projection writer는 adapter에 둔다.
- [x] runtime은 committed record 내용을 재구성하지 않고 reader 결과를 projection usecase에 전달한다.
- [x] primary commit의 선형화 지점을 변경하지 않는다.
- [x] update runtime과 desktop transport 변경을 섞지 않는다.

## 6. Configuration Rules

- [x] existing app-data root와 immutable body policy를 constructor에서 받는다.
- [x] environment 또는 외부 config file을 추가하지 않는다.
- [x] hidden path prefix는 local default이며 사용자 설정을 요구하지 않는다.
- [x] process 중간 설정 변경을 추가하지 않는다.
- [x] clean install은 projection root를 자동 생성한다.
- [x] 테스트는 temp app-data root를 명시적으로 주입한다.

## 7. Logging Requirements

### Product Log

- [x] runtime 내부 새 로그를 추가하지 않는다.
- [x] 상위 transport가 stable `RecoveryRequired`만 사용자 상태로 매핑하게 한다.
- [x] body/path/document ID/version ID 원문을 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 projection failure category와 masked operation만 허용한다.
- [x] 기본 비활성 정책을 유지한다.
- [x] hidden path 원문을 금지한다.

### Development Log

- [x] durable repository readback으로 검증한다.
- [x] print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] generic mutation primary commit 상태를 재사용한다.
- [x] runtime 후처리 결과는 `Projected`, `RecoveryRequired`로 명시한다.
- [x] fresh commit과 committed replay 모두 projection을 시도한다.
- [x] projection 실패는 committed revision을 삭제하거나 pointer를 되돌리지 않는다.
- [x] retry는 동일 operation terminal result를 replay한 뒤 projection을 재개한다.
- [x] 별도 boolean progress flag를 추가하지 않는다.

## 9. TDD Plan

- [x] create runtime의 current projection 부재를 실패 테스트로 먼저 작성한다.
- [x] fresh create title/body/revision projection readback 테스트를 작성한다.
- [x] hidden path 결정성 및 raw ID 비포함 테스트를 작성한다.
- [x] restart replay `AlreadyCurrent`와 history 무중복 테스트를 작성한다.
- [x] sidecar write failure 후 `RecoveryRequired`와 retry repair 테스트를 작성한다.
- [x] actual local version/pointer/journal/current adapters를 사용한다.
- [x] 새 runtime 설정과 logger는 추가하지 않는다.
- [x] state는 output/error 및 durable readback으로 검증한다.
- [x] create usecase와 local projection 회귀를 실행한다.
- [x] rustfmt/source boundary/diff 검증을 실행한다.
- [x] primary commit 뒤 failure에서도 history/pointer가 유지됨을 확인한다.

## 10. Implementation Checklist

- [x] existing create runtime integration test를 먼저 확장한다.
- [x] RED assertion을 확인한다.
- [x] create input read-only identity accessors를 추가한다.
- [x] hidden path generator를 local runtime에 추가한다.
- [x] runtime에 projection writer를 조립한다.
- [x] commit output record read와 projection 호출을 구현한다.
- [x] post-primary 오류를 `RecoveryRequired`로 매핑한다.
- [x] targeted tests를 통과시킨다.
- [x] 관련 회귀와 source boundary를 검증한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] fresh create가 current title/body를 게시한다.
- [x] current revision identity가 committed version/revision과 일치한다.
- [x] path가 deterministic hash이며 raw ID를 포함하지 않는다.
- [x] restart replay가 history를 늘리지 않는다.
- [x] projection 장애가 `RecoveryRequired`다.
- [x] retry가 동일 revision으로 projection을 복구한다.
- [x] invalid input은 write 전 실패한다.
- [x] 환경/global/log 정책 위반이 없다.
- [x] 계층 의존 방향이 유지된다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] create input identity accessor, SHA-256 hidden path, committed record direct read와 current projection 호출을 local create runtime에 연결했다.
- [x] `crates/cabinet-usecases/src/create_document_revision.rs`, `crates/cabinet-adapters/src/local_create_document_revision_runtime.rs`, create runtime integration test를 수정했다.
- [x] RED는 정상 create 뒤 current projection missing 2건과 projection blocker가 성공으로 오인되는 1건으로 확인했다. GREEN create runtime 3개, create/project usecase 8개, reader/projection/update/recovery 10개가 통과했다.
- [x] fresh create와 restart replay 뒤 첫 줄 title/body/revision이 current projection에 일치하고 path가 `notes/<64 hex>.md`이며 raw `doc-1`을 포함하지 않음을 확인했다.
- [x] sidecar root write failure가 `RecoveryRequired`를 반환하면서 primary pointer/history 1개를 유지하고, blocker 제거 후 같은 operation이 `Replayed`로 projection을 복구함을 확인했다.
- [x] 잔여 범위는 update runtime이 기존 current path를 보존한 채 같은 post-primary projection/retry 계약을 적용하는 것이다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] update runtime current path preservation과 projection 연결을 선택했다.
- [x] 다음 기능을 pre-commit path read, post-commit projection, replay recovery의 3개 단위로 제한했다.
- [x] 기존 path 보존, title 갱신, retry recovery를 필수 검증으로 둔다.
- [x] desktop transport 변경과 섞지 않는다.
- [x] `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task040.md`로 결정했다.
- [x] task039 완료 후에만 task040을 생성했다.
- [x] task040 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] projection 실패가 committed revision을 손상시키면 중지한다.
- [ ] retry가 중복 revision을 만들면 중지한다.
- [ ] hidden path가 raw internal ID를 노출하면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
