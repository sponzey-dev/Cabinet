# Task 049. Local attachment revision runtime and current projection

## 1. Task Purpose

- [x] Task 048의 authoritative attachment mutation usecase를 로컬 durable adapter에 조립한다.
- [x] Link/unlink revision이 재시작 뒤에도 current pointer, history, journal에서 동일하게 관찰되게 한다.
- [x] Primary commit 뒤 현재 문서 projection을 갱신하고 실패 시 중복 revision 없이 재시도할 수 있게 한다.

## 2. Current Context

- [x] Task 048은 body 보존, Known attachment snapshot, expected-current, no-op, operation replay 계약을 완성했다.
- [x] Create/update runtime은 local version store, pointer, metadata, guarded commit, journal, current projection의 검증된 조립 패턴을 제공한다.
- [x] Attachment mutation은 아직 composition root에서 concrete local adapter에 연결되지 않았다.
- [x] Association catalog는 기존 독립 projection이며 authoritative revision과의 수렴 계약을 후속 태스크에서 정의해야 한다.

## 3. Scope

### Included

- [x] `LocalMutateDocumentAttachmentsRuntime`에 version reader/store, pointer, fingerprint, metadata allocator, guarded commit, journal을 조립한다.
- [x] Link/unlink/no-op/replay 결과 뒤 authoritative record를 읽어 기존 문서 path를 보존한 current projection을 갱신한다.
- [x] Restart replay, stale current, legacy unknown, projection failure/retry가 history를 중복 생성하지 않는 adapter test를 작성한다.

### Excluded

- [x] Asset object 존재 검증과 파일 import/staging은 다루지 않는다.
- [x] Association catalog link/unlink projection과 startup reconciliation은 후속 태스크로 넘긴다.
- [x] Tauri command, client transport, 문서 첨부 panel은 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] Runtime input은 usecase DTO를 그대로 받고 workspace/document를 명시적 getter로 식별한다.
- [x] Expected committed record와 pointer는 clone reader로 주입하고 commit writer와 borrow를 분리한다.
- [x] 성공은 `Fresh`, `Replayed`, `NoChange` typed 결과를 그대로 반환한다.

### Functional Unit 2

- [x] Fresh link/unlink는 local version history를 정확히 한 개 늘리고 pointer를 새 version으로 이동한다.
- [x] 같은 operation 재시작 replay는 history를 늘리지 않고 같은 version/revision을 반환한다.
- [x] Stale expected current와 LegacyUnknown은 durable state를 변경하지 않는다.

### Functional Unit 3

- [x] Runtime은 mutation 전 current document projection에서 user path를 읽는다.
- [x] Commit 후 authoritative version record로 current projection을 갱신한다.
- [x] Projection 실패 retry는 journal replay 후 projection만 복구하고 revision을 중복 생성하지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 adapter와 adapter integration test이며 domain 규칙을 추가하지 않는다.
- [x] Runtime은 composition 역할만 수행하고 attachment transition을 복제하지 않는다.
- [x] Filesystem I/O는 local adapter 구현체에만 존재한다.
- [x] Usecase는 concrete adapter를 import하지 않는다.
- [x] Current projection은 authoritative committed record에서 생성한다.
- [x] Association projection은 primary commit과 다른 복구 step이므로 이 태스크에서 임시 직접 mutation하지 않는다.

## 6. Configuration Rules

- [x] `app_data_root`와 immutable `DocumentBodyPolicy`를 생성자에서 한 번 받는다.
- [x] 환경 변수, 설정 파일, runtime 재설정을 추가하지 않는다.
- [x] version/pointer/journal/projection root는 기존 local constants를 재사용한다.
- [x] 테스트는 임시 root와 명시적 body policy만 주입한다.
- [x] 외부 DB, 검색 서버, Git CLI, Node.js를 요구하지 않는다.
- [x] 최초 조립 이후 숨겨진 설정 조회를 수행하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Adapter 내부에 새 console 로그를 추가하지 않는다.
- [x] 후속 presentation 경계가 stable outcome/error code만 기록하도록 유지한다.
- [x] 문서 body, label, path, asset ID 원문을 기록하지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] 복구 진단은 journal state와 masked operation scope만 허용하는 후속 진단 계약으로 남긴다.

### Development Log

- [x] Durable 결과는 로그가 아니라 store readback assertion으로 검증한다.
- [x] Production 기본 경로에 development print를 추가하지 않는다.

## 8. State Machine Requirements

- [x] Mutation operation은 journal의 unclaimed -> claimed -> committed | failed 상태를 재사용한다.
- [x] Runtime 결과는 Fresh/Replayed/NoChange와 Conflict/LegacyBaselineRequired/RecoveryRequired를 구분한다.
- [x] Projection 실패는 primary commit을 취소하지 않고 RecoveryRequired가 된다.
- [x] Retry는 committed journal을 replay한 뒤 projection을 다시 실행한다.
- [x] Boolean flag 조합을 추가하지 않는다.
- [x] Association projection state는 후속 태스크에서 별도 명시한다.

## 9. TDD Plan

- [x] 존재하지 않는 local runtime을 호출하는 integration RED를 먼저 작성한다.
- [x] Fresh link와 restart replay의 pointer/history/snapshot/journal readback을 검증한다.
- [x] Unlink가 다른 attachment를 보존하는 durable test를 작성한다.
- [x] Stale expected current와 LegacyUnknown 무변경 test를 작성한다.
- [x] Current projection 장애 후 동일 operation retry가 history를 늘리지 않는 test를 작성한다.
- [x] 기존 create/update runtime 회귀를 실행한다.

## 10. Implementation Checklist

- [x] Adapter integration test와 fixture를 먼저 추가하고 RED를 확인한다.
- [x] Input workspace/document getter를 최소 공개 계약으로 추가한다.
- [x] Local runtime struct와 constructor를 구현한다.
- [x] Reader/allocator/commit/journal을 명시적으로 조립한다.
- [x] 기존 current document path를 읽고 authoritative record를 projection한다.
- [x] Adapter module을 export한다.
- [x] Targeted/regression/format/diff checks를 실행한다.

## 11. Validation Checklist

- [x] Fresh link/unlink가 current pointer와 history에 영속된다.
- [x] Restart replay가 같은 result를 반환하고 history를 중복 생성하지 않는다.
- [x] Snapshot body와 다른 attachment reference가 보존된다.
- [x] Stale/legacy 실패가 pointer/history/projection을 변경하지 않는다.
- [x] Projection failure retry가 새 revision을 만들지 않는다.
- [x] Current projection의 user path가 유지된다.
- [x] 외부 I/O가 adapter 경계를 벗어나지 않는다.
- [x] 환경 값을 실행 중 다시 읽지 않는다.

## 12. Completion Report

- [x] `local_mutate_document_attachments_runtime.rs`를 추가하고 version reader/store, pointer, fingerprint, metadata allocator, guarded commit, durable journal, current projection을 명시적으로 조립했다.
- [x] 존재하지 않는 module import로 RED를 확인한 뒤 input 식별자 getter와 runtime/module export만 추가해 integration test 4개를 GREEN으로 전환했다.
- [x] Link는 재시작 뒤 동일 operation을 Replayed로 반환하고 pointer/history/snapshot/journal이 같은 version을 가리키며 history count가 2에서 증가하지 않음을 검증했다.
- [x] Unlink는 body와 다른 attachment를 보존하고, stale/LegacyUnknown 실패는 durable state를 변경하지 않음을 readback했다.
- [x] Current projection identity write 장애는 RecoveryRequired를 반환하고, blocker 제거 후 같은 operation replay가 projection/path를 복구하면서 revision을 중복 생성하지 않음을 검증했다.
- [x] targeted test, create/update runtime, guarded commit, local version store, attachment usecase 회귀, `cargo check -p cabinet-adapters`, format/diff check가 통과했다.
- [x] 후속 태스크는 authoritative Known snapshot을 association catalog에 idempotent하게 reconcile하는 usecase와 projection 오류 계약을 정의한다. Asset object 검증과 UI 연결은 아직 포함하지 않는다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 revision-tagged association projection과 reconciliation을 최우선으로 평가한다.
- [x] Task 049 실제 결과를 기준으로 다음 기능 2~3개만 선택한다.
- [x] `AGENTS.md` 의존성/설정/로그/TDD 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 번호 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Existing local commit adapters cannot support attachment revisions.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한 또는 비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
