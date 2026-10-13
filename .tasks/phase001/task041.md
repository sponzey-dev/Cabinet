# Task 041. Authoritative desktop document mutation command

## 1. Task Purpose

- [x] client-generated version ID, snapshot reference, path가 없는 desktop create/update command를 제공한다.
- [x] Tauri adapter가 task039/task040 local runtime을 호출하고 typed result/error를 desktop response로 변환한다.
- [x] 구형 authoring query/history/restore 경로를 즉시 깨지 않고 mutation migration의 독립 리뷰 단위를 만든다.

## 2. Current Context

- [x] create/update authoritative runtimes는 current projection과 retry recovery까지 검증됐다.
- [x] 기존 `DesktopDocumentAuthoringRequestDto`는 create에 path/version/snapshot, update에 version/snapshot을 요구한다.
- [x] 기존 desktop runtime은 old version roots를 query/history/restore에 사용한다.
- [x] mutation과 query root migration을 한 번에 바꾸면 기존 데이터/테스트 범위가 과도하게 커진다.

## 3. Scope

### Included

- [x] operation/workspace/document/body/author/summary만 받는 create DTO와 expected-current를 추가한 update DTO를 정의한다.
- [x] create/update local runtime을 직렬화해 dispatch하는 desktop runtime을 구현한다.
- [x] success, conflict, invalid, storage, recovery-required response mapping과 Tauri command 등록을 검증한다.

### Excluded

- [x] React client가 새 command를 호출하는 변경은 후속 태스크로 넘긴다.
- [x] history/get-version/restore root migration을 수행하지 않는다.
- [x] 구형 command를 이 태스크에서 삭제하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] request DTO는 `create`와 `update` mutation kind를 명시한다.
- [x] create는 operation/workspace/document/body/author/summary만 가진다.
- [x] update는 위 필드와 expected current opaque token만 가진다.
- [x] path/version/snapshot 필드를 deserialize 계약에 포함하지 않는다.

### Functional Unit 2

- [x] desktop runtime은 app-data root/body policy로 create/update runtimes를 bootstrap에서 한 번 조립한다.
- [x] command execute는 mutex 안에서 mutation kind에 맞는 runtime만 호출한다.
- [x] success response는 kind/document/current-version opaque token을 반환한다.
- [x] body/path/snapshot/internal filesystem identity를 response에 포함하지 않는다.

### Functional Unit 3

- [x] invalid input은 non-retryable stable code다.
- [x] conflict/not-found는 non-retryable stable code로 보존한다.
- [x] storage/journal/metadata failure는 retryable로 분류한다.
- [x] `RecoveryRequired`는 retryable 및 `repair_required=true`로 반환한다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop adapter/Tauri command와 integration tests다.
- [x] mutation 규칙은 local/usecase runtime에 유지하고 desktop adapter는 DTO/response mapping만 수행한다.
- [x] filesystem과 metadata generation을 desktop DTO에 누출하지 않는다.
- [x] 구형 query runtime과 새 mutation runtime의 coexistence를 명시적 migration 상태로 기록한다.
- [x] process global singleton 대신 managed runtime state를 사용한다.
- [x] React 변경을 분리한다.

## 6. Configuration Rules

- [x] app-data root와 body max를 bootstrap에서 받아 immutable runtime을 조립한다.
- [x] environment를 command 실행 중 읽지 않는다.
- [x] runtime 설정 mutation을 추가하지 않는다.
- [x] clean install default roots를 사용한다.
- [x] 테스트는 temp root와 명시적 body policy를 사용한다.
- [x] 외부 service를 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이 adapter task에서 새 로그를 추가하지 않는다.
- [x] response에는 stable error code와 recovery flag만 둔다.
- [x] body/path/internal ID 원문을 로그에 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 masked operation과 error category만 허용한다.
- [x] 기본 비활성 정책을 유지한다.
- [x] raw request dump를 금지한다.

### Development Log

- [x] response serialization 및 durable readback test를 사용한다.
- [x] print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] domain mutation state는 기존 runtime을 재사용한다.
- [x] desktop adapter state는 `Success`, `Failure`, `RecoveryRequired` response로 명시한다.
- [x] mutex poison은 retryable runtime unavailable이다.
- [x] same operation retry semantics를 runtime에 위임한다.
- [x] adapter boolean flag로 commit progress를 추적하지 않는다.
- [x] response recovery flag는 domain error category에서만 파생한다.

## 9. TDD Plan

- [x] 새 DTO/runtime 부재 compile RED 테스트를 먼저 작성한다.
- [x] create request에 forbidden metadata field가 없음을 serialization/source contract로 검증한다.
- [x] create/update success와 current projection durable readback을 테스트한다.
- [x] changed payload/stale expected conflict mapping을 테스트한다.
- [x] projection blocker `RecoveryRequired` response mapping을 테스트한다.
- [x] actual local runtimes를 사용한다.
- [x] 새 설정/logger는 추가하지 않는다.
- [x] state는 response fields와 durable readback으로 검증한다.
- [x] Tauri command registration contract를 테스트한다.
- [x] rustfmt/desktop binary check/diff 검증을 실행한다.
- [x] 구형 command 회귀를 실행한다.

## 10. Implementation Checklist

- [x] desktop integration test를 먼저 작성한다.
- [x] RED compile failure를 확인한다.
- [x] mutation request/response DTO를 추가한다.
- [x] desktop mutation runtime state와 constructor를 추가한다.
- [x] create/update dispatch를 구현한다.
- [x] error mapping을 구현한다.
- [x] Tauri main command와 managed state를 등록한다.
- [x] targeted tests를 통과시킨다.
- [x] 관련 desktop/core 회귀를 검증한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] create DTO에 path/version/snapshot이 없다.
- [x] update DTO에 generated next version/snapshot이 없다.
- [x] create/update가 authoritative runtime을 호출한다.
- [x] success response가 opaque current version을 반환한다.
- [x] conflict/retry/recovery mapping이 안정적이다.
- [x] recovery response가 `repair_required=true`다.
- [x] current projection이 durable하게 갱신된다.
- [x] command execution 중 environment를 읽지 않는다.
- [x] 구형 query runtime 회귀가 유지된다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] `DesktopDocumentMutationRuntime`과 `execute_desktop_document_mutation` command를 추가해 create/update를 task039/task040 권위 runtime으로 전달했다.
- [x] `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src-tauri/src/main.rs`, `apps/desktop/src-tauri/tests/document_mutation_runtime_tests.rs`를 생성 또는 수정했다.
- [x] DTO/runtime 부재 상태에서 compile RED를 확인한 뒤 targeted 4 tests GREEN, 기존 authoring runtime 12 tests GREEN을 확인했다.
- [x] request serialization에 path/versionId/snapshotRef가 없고 success가 opaque current version만 반환함을 검증했다.
- [x] create/update durable current projection readback, changed-payload conflict, projection blocker recovery-required와 repair flag를 검증했다.
- [x] `/opt/homebrew/bin/cargo check -p cabinet-desktop-shell --bin cabinet-desktop-shell`, `cargo fmt --all -- --check`, `git diff --check`가 통과했다. React 전환 전 `document-versions`와 구형 `authoring-versions` query/history root 통합이 남았다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] TS 전환 전 새 mutation이 쓴 version을 기존 query/history가 보지 못하는 root 분리를 해결하기로 결정했다.
- [x] 다음 기능을 권위 current/history/version query 3개 단위로 제한한다.
- [x] revision metadata generator 제거와 operation ID retry 보존은 query 통합 후 TS 전환 태스크의 우선 범위로 남겼다.
- [x] `document-versions`와 구형 `authoring-versions` query/history root 분리를 실제 코드로 확인했다.
- [x] `AGENTS.md`의 현재/이력 query 분리, 경계 I/O, 명시적 입력·출력 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task042.md`로 결정했다.
- [x] task041 완료 후에만 task042를 생성한다.
- [x] task042 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] 새 command가 client-generated storage identity를 요구하면 중지한다.
- [ ] coexistence가 기존 query 데이터를 손상시키면 중지한다.
- [ ] recovery error를 success로 매핑해야 하면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
