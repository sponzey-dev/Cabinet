# Task 040. Update revision current projection and path preservation

## 1. Task Purpose

- [x] local update revision commit을 기존 문서 path를 보존하는 current projection과 연결한다.
- [x] 첫 줄 변경이 저장 직후 current title/body에 반영되고 restart replay에서도 동일하게 유지되게 한다.
- [x] post-primary projection 장애를 중복 revision 없이 같은 operation으로 복구한다.

## 2. Current Context

- [x] task039는 create commit과 deterministic hidden-path current projection을 연결했다.
- [x] update input은 path를 받지 않으며 기존 문서의 current projection path를 보존해야 한다.
- [x] `LocalUpdateDocumentRevisionRuntime`은 현재 version/pointer/journal만 갱신한다.
- [x] current projection이 missing/corrupt하면 update 후 path를 안전하게 결정할 수 없다.

## 3. Scope

### Included

- [x] update input workspace/document identity의 read-only accessor를 제공한다.
- [x] primary commit 전에 existing current record를 읽어 path를 확보하고 missing/corrupt를 차단한다.
- [x] commit/replay 후 full record를 읽고 projection하며 장애/retry를 검증한다.

### Excluded

- [x] desktop command/DTO와 React 저장 controller는 후속 태스크로 넘긴다.
- [x] path 변경/rename 기능을 추가하지 않는다.
- [x] search/link/graph/attachment fanout을 실행하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] runtime은 workspace/document를 typed value로 검증한다.
- [x] existing current record의 path만 projection input으로 보존한다.
- [x] current missing/storage/corruption은 primary commit 전에 `RecoveryRequired`다.
- [x] path 원문을 로그로 출력하지 않는다.

### Functional Unit 2

- [x] update usecase fresh/replay 결과의 version ID로 full committed record를 direct read한다.
- [x] projection은 new body의 첫 줄 제목과 기존 path, new version/revision을 저장한다.
- [x] known 및 legacy attachment snapshot은 version record에 보존되고 projection 단계에서 변경하지 않는다.
- [x] stale expected current는 기존 update error와 durable no-write 계약을 유지한다.

### Functional Unit 3

- [x] post-primary projection read/write 실패는 `RecoveryRequired`다.
- [x] 같은 operation retry는 existing committed revision을 replay하고 projection을 재시도한다.
- [x] retry 뒤 history length와 revision ordinal이 증가하지 않는다.
- [x] restart 뒤 current title/body/path가 committed record와 일치한다.

## 5. Architecture Notes

- [x] 변경 계층은 update DTO accessor와 local adapter composition/test다.
- [x] current path read는 `DocumentRepository` port 구현에서 수행한다.
- [x] full record read와 projection은 task038/task036 계약을 재사용한다.
- [x] update usecase의 attachment preservation과 expected-current rule을 재구현하지 않는다.
- [x] filesystem I/O는 local adapters에만 있다.
- [x] desktop transport 변경을 섞지 않는다.

## 6. Configuration Rules

- [x] existing app-data root/body policy를 constructor에서만 받는다.
- [x] environment와 external config file을 추가하지 않는다.
- [x] process 중간 설정 변경을 추가하지 않는다.
- [x] current/projection/version root constants를 재사용한다.
- [x] 테스트는 temp root를 주입한다.
- [x] 외부 service를 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] runtime 내부 로그를 추가하지 않는다.
- [x] typed `RecoveryRequired`와 existing conflict category를 보존한다.
- [x] body/path/internal ID 원문을 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 masked operation, revision ordinal, projection outcome만 허용한다.
- [x] 기본 비활성 정책을 유지한다.
- [x] local root와 path 원문을 금지한다.

### Development Log

- [x] durable readback assertion을 사용한다.
- [x] print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] generic mutation commit/replay 상태를 재사용한다.
- [x] precondition failure는 primary write 전 `RecoveryRequired`다.
- [x] post-primary projection 실패도 `RecoveryRequired`지만 pointer/history를 유지한다.
- [x] same operation retry는 `Replayed -> Projected`로 수렴한다.
- [x] stale expected-current는 `Conflict` terminal semantics를 유지한다.
- [x] boolean progress flag를 추가하지 않는다.

## 9. TDD Plan

- [x] update runtime current projection 부재를 실패 테스트로 먼저 작성한다.
- [x] seeded current path 보존과 first-line title/body 갱신 테스트를 작성한다.
- [x] restart replay current identity/history 무중복 테스트를 작성한다.
- [x] projection sidecar 장애 `RecoveryRequired`와 retry repair 테스트를 작성한다.
- [x] missing current projection이 primary commit 전 실패하는 테스트를 작성한다.
- [x] actual local adapters를 사용한다.
- [x] 새 설정/logger는 추가하지 않는다.
- [x] output/error와 durable readback으로 상태를 검증한다.
- [x] update/create/projection 회귀를 실행한다.
- [x] rustfmt/source boundary/diff 검증을 실행한다.
- [x] attachment preservation assertion을 유지한다.

## 10. Implementation Checklist

- [x] update runtime integration test를 먼저 확장한다.
- [x] RED assertion을 확인한다.
- [x] update input identity accessors를 추가한다.
- [x] runtime current path reader를 조립한다.
- [x] pre-primary path validation을 구현한다.
- [x] committed record read와 projection 호출을 구현한다.
- [x] post-primary 오류를 `RecoveryRequired`로 매핑한다.
- [x] targeted tests를 통과시킨다.
- [x] 관련 회귀와 boundary를 검증한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] update가 existing path를 보존한다.
- [x] first-line title과 body가 current projection에 갱신된다.
- [x] projection version/revision이 pointer/history와 일치한다.
- [x] restart replay가 history를 늘리지 않는다.
- [x] sidecar 장애가 `RecoveryRequired`다.
- [x] retry가 same revision projection을 복구한다.
- [x] missing current는 primary write 전에 실패한다.
- [x] stale/missing expected version no-write가 유지된다.
- [x] 환경/global/log 정책 위반이 없다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] update input identity accessor, pre-primary current path read, committed record direct read와 post-primary current projection을 local update runtime에 연결했다.
- [x] `crates/cabinet-usecases/src/update_document_revision.rs`, `crates/cabinet-adapters/src/local_update_document_revision_runtime.rs`, update runtime integration test를 수정했다.
- [x] RED는 missing current인데 commit 성공 1건, current body 미갱신 2건, projection blocker 성공 오인 1건으로 확인했다. GREEN update runtime 4개, usecase 12개, create/reader/projection/recovery 11개가 통과했다.
- [x] revision 2의 first-line title/body가 current projection에 반영되고 기존 `notes/original.md` path와 attachment snapshot이 보존됨을 확인했다.
- [x] missing current는 history 1에서 `RecoveryRequired`, sidecar 장애는 history 2를 유지한 `RecoveryRequired`, 동일 operation retry는 revision 2/history 2로 복구됨을 확인했다.
- [x] 잔여 범위는 desktop이 client-generated version/snapshot/path를 보내는 구형 mutation command를 authoritative runtime command로 단계적으로 교체하는 것이다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] desktop authoritative create/update mutation command 경계를 다음 작업으로 선택했다.
- [x] 다음 기능을 mutation DTO, runtime dispatch, response/error mapping의 3개 단위로 제한했다.
- [x] client-generated version/snapshot/path가 없는 별도 command를 우선 추가한다.
- [x] React UI 변경 전 Tauri command contract를 검증한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task041.md`로 결정했다.
- [x] task040 완료 후에만 task041을 생성했다.
- [x] task041 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] existing path를 무손실로 읽을 수 없으면 중지한다.
- [ ] projection 장애가 committed revision을 손상시키면 중지한다.
- [ ] retry가 중복 revision을 만들면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
