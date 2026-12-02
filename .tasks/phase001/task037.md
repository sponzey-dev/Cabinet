# Task 037. Durable local current revision projection

## 1. Task Purpose

- [x] task036의 revision-guarded projection port를 local filesystem adapter로 구현한다.
- [x] authoritative current pointer와 일치하는 committed revision만 `authoring-current`에 반영해 UI read model의 stale overwrite를 차단한다.
- [x] 완료 후 create/update runtime이 projection step을 호출할 durable 경계를 갖게 한다.

## 2. Current Context

- [x] task036은 title/path/body/version/revision projection contract와 stable errors를 검증했다.
- [x] 기존 `LocalDocumentRepository`는 current metadata/body/path index를 저장하지만 version/revision identity를 저장하지 않는다.
- [x] 새 authoritative pointer root는 `document-current-pointers`, UI current root는 `authoring-current`다.
- [x] 기존 current record에는 revision sidecar가 없으므로 첫 authoritative write가 무손실로 이를 보강해야 한다.

## 3. Scope

### Included

- [x] authoritative pointer를 확인하는 local projection writer를 구현한다.
- [x] version/revision sidecar를 atomic file로 저장하고 restart idempotency를 지원한다.
- [x] stale, same-revision conflict, corrupt sidecar에서 current record 무변경을 검증한다.

### Excluded

- [x] create/update runtime에 projection을 호출하는 변경은 후속 태스크로 넘긴다.
- [x] desktop DTO와 React UI를 변경하지 않는다.
- [x] search/link/graph/attachment projection을 갱신하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] constructor는 app-data root와 body policy를 명시적으로 받는다.
- [x] pointer가 없거나 incoming version과 다르면 current document와 sidecar를 쓰지 않는다.
- [x] pointer storage failure와 corruption을 typed projection error로 변환한다.
- [x] filesystem 접근은 adapter 내부에만 둔다.

### Functional Unit 2

- [x] sidecar는 schema version, encoded version ID, 양수 revision number만 저장한다.
- [x] incoming revision이 낮으면 `StaleRevision`, 같은 revision의 다른 version이면 `RevisionConflict`를 반환한다.
- [x] 동일 version/revision/record 재실행은 `AlreadyCurrent`를 반환한다.
- [x] 동일 identity인데 record가 다르면 corrupted projection으로 거부한다.

### Functional Unit 3

- [x] 더 높은 authoritative revision은 `LocalDocumentRepository`에 current record를 저장한 뒤 sidecar를 atomic replace한다.
- [x] restart 뒤 current record와 sidecar를 읽어 idempotent replay를 판정한다.
- [x] legacy current record에 sidecar가 없어도 현재 pointer와 일치하는 incoming projection으로 migration한다.
- [x] stale/conflict/corruption 실패에서 기존 title/path/body와 sidecar bytes가 바뀌지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 local infrastructure adapter와 integration test다.
- [x] adapter는 domain 제목 규칙이나 revision allocation을 재구현하지 않는다.
- [x] authoritative pointer read는 existing port 구현을 조립하되 외부에 concrete type을 누출하지 않는다.
- [x] current record 저장은 existing `DocumentRepository` 계약을 재사용한다.
- [x] sidecar는 projection freshness metadata이며 authoritative version snapshot을 복제하지 않는다.
- [x] runtime 직렬화 하에서 pointer check와 write가 실행된다는 현재 개인용 local process 전제를 기록한다.

## 6. Configuration Rules

- [x] app-data root와 immutable body policy만 constructor에서 받는다.
- [x] environment 또는 외부 config file을 읽지 않는다.
- [x] root names는 local runtime constants를 재사용한다.
- [x] process 중간 설정 변경을 추가하지 않는다.
- [x] clean install에서는 디렉터리를 write 시 자동 생성한다.
- [x] 테스트는 temp app-data root를 직접 주입한다.

## 7. Logging Requirements

### Product Log

- [x] adapter 내부 Product Log를 추가하지 않는다.
- [x] typed outcome/error를 recovery runtime에 반환한다.
- [x] path/body/version 원문을 출력하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 허용 정보는 masked document, expected/actual revision ordinal, outcome뿐이다.
- [x] 기본 비활성과 짧은 보존 정책을 유지한다.
- [x] filesystem root 원문을 금지한다.

### Development Log

- [x] durable readback assertion을 사용한다.
- [x] 임시 stdout/stderr 출력을 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] write decision은 `Missing`, `Current`, `Stale`, `Conflicting`, `Corrupted`의 명시적 판정으로 구현한다.
- [x] `Missing -> Applied`, `lower -> Applied`, `same/same -> AlreadyCurrent`를 테스트한다.
- [x] `higher stored -> StaleRevision`, `same/different -> RevisionConflict`를 테스트한다.
- [x] pointer mismatch는 primary current가 아니므로 stale로 거부한다.
- [x] 장기 recovery 상태는 이 adapter가 아니라 operation journal/usecase가 관리한다.
- [x] boolean flag 조합을 추가하지 않는다.

## 9. TDD Plan

- [x] local adapter module 부재 RED 테스트를 먼저 작성한다.
- [x] clean apply와 current record/sidecar readback 테스트를 작성한다.
- [x] restart same projection `AlreadyCurrent` 테스트를 작성한다.
- [x] revision 2 update와 first-line title readback 테스트를 작성한다.
- [x] stale pointer/version/revision 및 same revision conflict 무변경 테스트를 작성한다.
- [x] corrupt sidecar 무변경 테스트를 작성한다.
- [x] actual local pointer/repository와 temp filesystem을 사용한다.
- [x] 새 설정과 logger가 없어 해당 테스트는 source boundary로 검증한다.
- [x] 최소 구현 후 repository/pointer/runtime 회귀를 실행한다.
- [x] rustfmt와 diff 검증을 실행한다.
- [x] legacy sidecar-missing migration을 검증한다.

## 10. Implementation Checklist

- [x] integration test를 먼저 작성한다.
- [x] RED compile failure를 확인한다.
- [x] local writer struct와 constructor를 추가한다.
- [x] sidecar encode/decode와 atomic write를 구현한다.
- [x] pointer guard와 revision decision을 구현한다.
- [x] current repository write 및 idempotent record 비교를 구현한다.
- [x] adapter module을 export한다.
- [x] targeted tests를 통과시킨다.
- [x] 관련 회귀와 source boundary를 검증한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] authoritative pointer version만 적용된다.
- [x] 첫 apply가 current record와 sidecar를 저장한다.
- [x] restart replay가 `AlreadyCurrent`다.
- [x] higher revision update가 title/body를 갱신한다.
- [x] stale/conflict/corrupt 요청이 기존 bytes를 변경하지 않는다.
- [x] legacy current record가 데이터 손실 없이 sidecar를 얻는다.
- [x] filesystem I/O가 adapter에만 있다.
- [x] 환경/global singleton 접근이 없다.
- [x] 로그 payload 노출이 없다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] authoritative pointer를 두 번 확인하고 revision sidecar guard 뒤 `authoring-current`를 갱신하는 local projection writer를 구현했다.
- [x] `crates/cabinet-adapters/src/local_current_document_revision_projection.rs`, adapter module export, `crates/cabinet-adapters/tests/local_current_document_revision_projection_tests.rs`를 생성·수정했다.
- [x] RED는 adapter module 부재 compile failure로 확인했다. GREEN targeted 4개, create/update/recovery 5개, current repository/pointer 8개가 통과했고 adapter library check, source boundary scan, diff check도 통과했다.
- [x] clean apply 뒤 restart replay가 `AlreadyCurrent`, revision 2가 첫 줄 제목과 body를 갱신하며, legacy current는 path/body를 유지한 채 sidecar를 얻음을 readback으로 확인했다.
- [x] pointer mismatch, 낮은 revision, 같은 revision의 다른 version, corrupt sidecar에서 metadata/body/identity bytes가 바뀌지 않음을 확인했다.
- [x] 잔여 위험은 create/update runtime이 commit 결과의 full `VersionRecord`를 다시 읽고 projection usecase를 호출하지 않는다는 점이다. post-primary projection 실패의 recovery 결과도 runtime에서 보존해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] commit 결과와 projection 연결 전에 full committed record direct reader가 필요함을 확인했다.
- [x] 다음 기능을 record read port, local implementation, corruption/restart 검증의 3개 단위로 제한했다.
- [x] post-primary projection failure를 후속 runtime에서 `RecoveryRequired`로 보존한다.
- [x] desktop transport 교체 전 runtime restart recovery를 검증한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task038.md`로 결정했다.
- [x] task037 완료 후에만 task038을 생성했다.
- [x] task038 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] stale projection이 current record를 변경하면 중지한다.
- [ ] legacy migration이 기존 body/path를 잃으면 중지한다.
- [ ] pointer root 계약이 authoritative runtime과 다르면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
