# Task 030. Document mutation request fingerprint identity

## 1. Task Purpose

- [x] 동일 `operation_id`로 서로 다른 mutation payload가 제출될 때 기존 성공을 잘못 재생하지 않도록 요청 fingerprint를 operation identity에 포함한다.
- [x] `.tasks/plan.md` Phase 2의 create/update 멱등성과 Section 9.5의 prepared revision 재사용 계약을 안전하게 만든다.
- [x] 완료 후 journal은 원문 본문·제목·첨부 목록을 저장하지 않으면서 동일 요청과 변경된 요청을 구분해야 한다.

## 2. Current Context

- [x] `DocumentOperationIdentity`는 operation/workspace/document/kind/expected-current만 비교한다.
- [x] 같은 operation ID와 동일 문서에 다른 body를 제출해도 journal claim이 같은 identity로 판단하는 결손이 있다.
- [x] local journal은 additive schema version 1 JSON이며 legacy record 호환 테스트가 존재한다.
- [x] task029가 내부 revision metadata 생성 계약을 완료했지만 이 결손을 해결하기 전 authoring command 연결은 안전하지 않다.

## 3. Scope

### Included

- [x] bounded opaque `DocumentMutationFingerprint` 값과 operation identity 결합/accessor를 추가한다.
- [x] local operation journal에 fingerprint를 additive optional field로 저장하고 재시작 후 복원한다.
- [x] 동일 operation ID의 다른 fingerprint conflict와 legacy field 부재 호환을 테스트한다.

### Excluded

- [x] body/author/summary를 hash하는 concrete 알고리즘은 구현하지 않는다.
- [x] create/update authoring 유스케이스를 변경하지 않는다.
- [x] journal에 mutation 원문 또는 파일명을 저장하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] fingerprint는 trim 후 비어 있지 않고 control character가 없으며 최대 길이를 넘지 않는 opaque value다.
- [x] 기존 identity constructor는 legacy 호환을 위해 fingerprint 없음으로 유지하고 명시적 builder로 fingerprint를 결합한다.
- [x] fingerprint가 다른 identity는 동일하지 않으며 journal claim에서 `IdentityConflict`가 된다.
- [x] domain은 hash library와 payload serialization 형식에 의존하지 않는다.

### Functional Unit 2

- [x] local journal은 `request_fingerprint` optional field를 durable record에 저장한다.
- [x] 재시작 readback은 fingerprint를 포함한 domain identity를 복원한다.
- [x] 기존 field가 없는 schema 1 record는 fingerprint 없음으로 읽는다.
- [x] journal JSON에는 body, title, attachment label 또는 asset payload가 포함되지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 domain value/identity, local adapter serializer, contract/integration tests다.
- [x] domain은 opaque fingerprint의 형식 경계만 검증하고 생성 알고리즘을 알지 못한다.
- [x] usecase가 후속 태스크에서 canonical mutation input을 fingerprint port에 전달한다.
- [x] local adapter만 filesystem/JSON I/O를 수행한다.
- [x] 기존 identity constructor와 legacy journal read를 보존한다.
- [x] request fingerprint를 사용자 식별자나 UI label로 사용하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] fingerprint algorithm 선택을 runtime 설정으로 노출하지 않는다.
- [x] fingerprint는 command 생성 시 명시적으로 identity에 전달한다.
- [x] journal read 중 환경/전역 설정을 조회하지 않는다.
- [x] schema migration은 optional field read로 자동 처리한다.
- [x] 수동 설정 파일 편집을 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 새 Product Log를 추가하지 않는다.
- [x] fingerprint 원문을 Product Log에 기록하지 않는다.
- [x] 기존 stable `identity_conflict` code만 상위 경계에서 사용한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 필요 시 fingerprint 존재 여부만 기록하고 값을 기록하지 않는다.
- [x] 기본 비활성 정책을 유지한다.
- [x] payload 원문을 기록하지 않는다.

### Development Log

- [x] 테스트 assertion으로 durable field를 검증하고 runtime print를 추가하지 않는다.
- [x] fixture에 실제 사용자 데이터 원문을 넣지 않는다.
- [x] production 기본 경로에 개발 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 만들지 않는다.
- [x] fingerprint 비교는 journal의 `Missing -> Claimed` guard에 포함한다.
- [x] existing identity와 fingerprint가 다르면 terminal record를 변경하지 않고 `IdentityConflict`를 반환한다.
- [x] legacy identity는 fingerprint 없음 상태로 명시적으로 표현한다.
- [x] terminal Committed/Failed record를 덮어쓰지 않는다.
- [x] boolean fingerprint-match flag를 durable state로 저장하지 않는다.

## 9. TDD Plan

- [x] 서로 다른 fingerprint identity가 동일하지 않은 domain 실패 테스트를 먼저 작성한다.
- [x] invalid/oversize fingerprint가 stable error로 거부되는 테스트를 작성한다.
- [x] local journal restart readback과 different-fingerprint conflict 실패 테스트를 작성한다.
- [x] schema 1 legacy fixture의 field 부재 read 테스트를 유지한다.
- [x] serialized journal에 payload field가 없는지 검증한다.
- [x] filesystem은 temporary directory adapter test에만 사용한다.
- [x] RED 후 최소 value/builder/serializer 구현을 작성한다.
- [x] 기존 commit/recovery/local journal 회귀를 실행한다.
- [x] source boundary와 `git diff --check`를 실행한다.
- [x] 테스트 통과 후 serializer mapping 중복만 정리한다.

## 10. Implementation Checklist

- [x] domain과 local journal 테스트를 먼저 수정한다.
- [x] RED 결과를 기록한다.
- [x] fingerprint value/error/accessor를 구현한다.
- [x] identity builder와 equality 계약을 구현한다.
- [x] optional serializer field와 legacy default를 구현한다.
- [x] restart/conflict/no-payload 검증을 통과시킨다.
- [x] 기존 constructor call site를 불필요하게 변경하지 않는다.
- [x] schema version을 불필요하게 올리지 않는다.
- [x] rustfmt와 관련 회귀를 실행한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] 다른 fingerprint는 identity conflict다.
- [x] 같은 fingerprint 재시도는 기존 terminal 결과를 재사용할 수 있다.
- [x] fingerprint가 없는 legacy record를 읽을 수 있다.
- [x] restart 뒤 fingerprint가 보존된다.
- [x] journal에 mutation 원문이 없다.
- [x] domain에 hash/filesystem/serde 의존성이 없다.
- [x] adapter 밖에서 JSON/filesystem을 접근하지 않는다.
- [x] 기존 commit/recovery 동작이 유지된다.
- [x] 환경 또는 설정 변경이 없다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] 변경한 fingerprint 계약을 요약한다.
  - `DocumentMutationFingerprint`를 bounded opaque value로 추가하고 optional identity 구성요소로 결합했다.
  - 같은 operation identity라도 fingerprint가 다르면 journal claim이 `IdentityConflict`를 반환한다.
- [x] 생성/수정 파일을 기록한다.
  - 수정: `crates/cabinet-domain/src/document_revision.rs`, domain contract test, local journal adapter와 integration test, `.tasks/task030.md`.
- [x] RED/GREEN 및 회귀 결과를 기록한다.
  - RED: fingerprint type, error, builder, accessor 부재로 domain test가 8개 compile error를 냈다.
  - GREEN: domain 4 passed, local journal 8 passed.
  - 회귀: commit/metadata/recovery usecase 20 passed, guarded/local flow/recovery 11 passed, port contract 5 passed.
- [x] legacy serializer 호환 결과를 기록한다.
  - `request_fingerprint`가 없는 기존 schema 1 record는 fingerprint 없음으로 읽히며 기존 `failure_code` 부재 fixture도 함께 통과했다.
  - schema version은 올리지 않았고 additive optional JSON field만 사용했다.
- [x] fingerprint 생성/authoring 연결 잔여 위험을 기록한다.
  - canonical payload 직렬화와 SHA-256 adapter는 아직 없으며 create/update command도 fingerprint를 생성하지 않는다.
  - fingerprint canonicalization이 플랫폼별로 달라지지 않도록 공통 port input DTO와 local adapter contract가 필요하다.
- [x] 후속 태스크 범위를 기록한다.
  - task031은 canonical create payload fingerprint port와 내부 metadata를 사용해 known-empty snapshot을 common commit으로 제출하는 create revision usecase를 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 internal metadata와 fingerprint를 사용하는 create authoring command를 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] body validation과 known-empty attachment snapshot을 포함한다.
- [x] common commit/journal 경계를 재사용한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task031.md`로 결정한다.
- [x] task030 완료 후 task031을 생성한다.
- [x] task031 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] legacy journal을 안전하게 읽을 수 없으면 중지한다.
- [ ] fingerprint 저장에 payload 원문이 필요하면 중지한다.
- [ ] identity 변경이 terminal record를 덮어써야 하면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
