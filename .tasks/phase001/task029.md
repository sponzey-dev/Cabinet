# Task 029. Internal document revision metadata generation contracts

## 1. Task Purpose

- [x] version ID, snapshot reference, timestamp, revision number 생성 책임을 presentation input에서 usecase/port 경계로 이동할 기반을 만든다.
- [x] `.tasks/plan.md` Phase 2의 create/update command에서 internal version identity를 제거하는 목표에 기여한다.
- [x] 완료 후 상위 command는 operation/workspace/document/expected-current만 제공하고 새 revision metadata는 injected ports로 생성 가능해야 한다.

## 2. Current Context

- [x] 기존 `CreateDocumentInput`, `UpdateDocumentInput`, desktop command는 version ID와 snapshot reference를 직접 받는다.
- [x] guarded commit은 완전한 revision/timestamp를 가진 VersionRecord를 요구한다.
- [x] 현재 공통 metadata generator/clock/revision allocator port가 없다.
- [x] 기존 create/update를 즉시 제거하면 넓은 UI/runtime 회귀가 발생하므로 계약과 생성 로직을 먼저 분리한다.

## 3. Scope

### Included

- [x] version ID generator, snapshot reference generator, revision clock, revision number allocator port를 정의한다.
- [x] 명시적 workspace/document/expected-current로 새 immutable metadata를 생성하는 usecase를 구현한다.
- [x] generator/allocator 오류, expected-current 전달, deterministic output을 fake ports로 검증한다.

### Excluded

- [x] 기존 CreateDocumentInput/UpdateDocumentInput을 제거하지 않는다.
- [x] desktop command transport를 변경하지 않는다.
- [x] concrete random/time/history adapter를 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] 내부 revision metadata 생성 포트를 domain type 기반으로 정의한다.
- [x] version ID, snapshot ref, positive timestamp, next revision을 각각 명시적 trait method로 반환한다.
- [x] allocator 입력은 workspace/document/expected-current이고 출력은 monotonic revision number다.
- [x] filesystem/clock/random library type을 port에 노출하면 실패다.

### Functional Unit 2

- [x] metadata usecase가 generator -> snapshot generator -> clock -> allocator 순서로 값을 수집한다.
- [x] 출력은 version ID, snapshot ref, timestamp, revision number를 가진 immutable DTO다.
- [x] zero timestamp, port failure, expected-current 불일치는 typed error다.
- [x] fake ports를 주입해 정상/실패/call order를 검증한다.

## 5. Architecture Notes

- [x] 변경 계층은 port와 usecase 및 contract tests다.
- [x] port는 domain identity/value만 사용하고 infrastructure 구현을 알지 못한다.
- [x] usecase는 외부 시간/random/history를 직접 접근하지 않는다.
- [x] presentation은 후속 태스크에서 이 usecase를 통해 metadata를 받는다.
- [x] allocator의 storage 접근은 후속 adapter에서 구현한다.
- [x] global UUID/time/env 접근을 금지한다.

## 6. Configuration Rules

- [x] 외부 설정/환경 변수를 추가하지 않는다.
- [x] generator/clock/allocator는 execute 인자로 명시적으로 주입한다.
- [x] runtime 중간 generator 정책 변경을 허용하지 않는다.
- [x] 테스트는 deterministic fake 값을 사용한다.
- [x] ID 형식 정책은 domain value constructor로 검증한다.
- [x] retry를 usecase 내부에 숨기지 않는다.

## 7. Logging Requirements

### Product Log

- [x] logger를 추가하지 않는다.
- [x] metadata 원문 ID를 Product Log payload로 만들지 않는다.
- [x] stable error code만 상위 경계에 제공한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 generator kind/count만 허용한다.
- [x] ID 원문을 기록하지 않는다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] fake call trace assertion을 사용한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] 단순 동기 생성 흐름이므로 durable 상태머신은 사용하지 않는다.
- [x] call order는 GeneratingVersion -> GeneratingSnapshot -> ReadingClock -> AllocatingRevision -> Completed다.
- [x] 어느 단계든 실패하면 후속 port를 호출하지 않는다.
- [x] side effect commit은 수행하지 않는다.
- [x] retry/idempotency는 operation journal 태스크에서 담당한다.
- [x] boolean progress flag를 사용하지 않는다.

## 9. TDD Plan

- [x] port contract compile/stable error 테스트를 먼저 작성한다.
- [x] 정상 metadata/call order 테스트를 작성한다.
- [x] generator failure short-circuit 테스트를 작성한다.
- [x] zero timestamp 거부 테스트를 작성한다.
- [x] allocator conflict/storage mapping 테스트를 작성한다.
- [x] fake ports로 모든 외부 의존성을 대체한다.
- [x] environment/filesystem 부재를 source scan한다.
- [x] RED 후 최소 계약/usecase를 구현한다.
- [x] 통과 후 error mapping 중복을 정리한다.
- [x] 기존 commit/recovery 회귀를 실행한다.

## 10. Implementation Checklist

- [x] port/usecase 테스트를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] generator/clock/allocator port를 구현한다.
- [x] metadata output/error/usecase를 구현한다.
- [x] explicit expected-current allocator input을 구현한다.
- [x] call order/short-circuit를 구현한다.
- [x] concrete adapter를 추가하지 않는다.
- [x] 기존 create/update API를 변경하지 않는다.
- [x] rustfmt/boundary/diff check를 실행한다.
- [x] 관련 회귀를 실행한다.

## 11. Validation Checklist

- [x] output에 네 immutable metadata가 모두 있다.
- [x] call order가 명시적이다.
- [x] 실패 뒤 후속 port가 호출되지 않는다.
- [x] zero timestamp가 거부된다.
- [x] allocator가 expected-current를 입력으로 받는다.
- [x] usecase가 filesystem/random/system time을 직접 접근하지 않는다.
- [x] port에 infrastructure type이 없다.
- [x] 기존 public create/update 동작이 바뀌지 않는다.
- [x] fake ports로 테스트 가능하다.
- [x] 관련 테스트와 diff 검증이 통과한다.

## 12. Completion Report

- [x] metadata 생성 계약을 요약한다.
  - `VersionId`, `DocumentSnapshotRef`, epoch timestamp, `DocumentRevisionNumber`를 각각 주입 포트에서 얻고 하나의 immutable output으로 반환한다.
- [x] 생성/수정 파일을 기록한다.
  - 생성: `crates/cabinet-ports/src/document_revision_metadata.rs`, `crates/cabinet-usecases/src/document_revision_metadata.rs`, `crates/cabinet-usecases/tests/document_revision_metadata_tests.rs`.
  - 수정: 두 crate의 `src/lib.rs`, `.tasks/task029.md`.
- [x] 최초/최종 테스트 결과를 기록한다.
  - RED: metadata port/usecase module 부재로 contract test가 compile failure했다.
  - GREEN: `cargo test -p cabinet-usecases --test document_revision_metadata_tests` 결과 4 passed.
  - 회귀: commit/recovery usecase 16 passed, revision port contracts 9 passed, guarded/local journal/recovery adapters 16 passed.
- [x] 오류/call order 경계를 기록한다.
  - 순서는 version -> snapshot -> clock -> allocator로 고정했고 실패 이후 port 호출은 중단한다.
  - zero timestamp와 generation/conflict/storage 오류를 안정적인 error code로 노출한다.
- [x] concrete adapter/create-update 전환 잔여 위험을 기록한다.
  - 실제 local ID/clock/revision allocator 구현과 기존 presentation 입력 제거는 아직 남아 있다.
  - revision allocator는 current pointer와 이력의 일관성을 보장해야 하므로 별도 adapter 계약과 재시작 테스트가 필요하다.
- [x] 다음 태스크 범위를 기록한다.
  - authoring 연결 전 점검에서 같은 operation ID의 서로 다른 payload를 현재 identity가 구분하지 못하는 결손을 발견했다.
  - task030은 원문을 journal에 저장하지 않는 mutation fingerprint identity와 durable 호환성을 먼저 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 최종 목표에 도달하지 않았으므로 다음 태스크가 필요함을 확인한다.
- [x] 미달성이면 metadata 결과를 사용하는 create authoring 범위를 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] TDD와 local integration을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task030.md`로 결정한다.
- [x] task029 완료 후 task030을 생성한다.
- [x] task030 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] metadata 생성 책임을 presentation에서 분리할 수 없으면 중지한다.
- [ ] revision allocator가 expected-current를 검증할 수 없으면 중지한다.
- [ ] 기존 create/update 호환성을 보존할 수 없으면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
