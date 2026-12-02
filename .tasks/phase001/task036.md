# Task 036. Revision-guarded current document projection contract

## 1. Task Purpose

- [x] authoritative revision commit 이후 UI와 query가 읽을 현재 문서 record를 같은 revision으로 투영하는 공통 계약을 정의한다.
- [x] `.tasks/plan.md` Phase 2의 projection step 및 Phase 7의 authoritative convergence 기반을 제공한다.
- [x] 완료 후 local adapter가 stale revision을 거부하고 현재 문서 projection을 durable하게 저장할 수 있어야 한다.

## 2. Current Context

- [x] task035에서 local update revision commit, attachment preservation, restart replay, stale no-write가 검증됐다.
- [x] desktop authoring은 구형 `LocalDocumentRepository`와 client-generated version metadata를 사용한다.
- [x] authoritative version/pointer root와 UI가 읽는 `authoring-current` projection 사이에 version/revision이 포함된 write contract가 없다.
- [x] UI transport를 먼저 교체하면 저장 성공 뒤 화면이 이전 본문과 제목을 표시할 수 있다는 제약을 기록한다.

## 3. Scope

### Included

- [x] version identity, revision number, current document record를 묶는 projection value를 정의한다.
- [x] applied/idempotent 결과와 stale/conflicting/storage 오류를 구분하는 writer port를 정의한다.
- [x] committed `VersionRecord`와 path에서 첫 줄 제목 및 current record를 만드는 projection usecase를 TDD로 구현한다.

### Excluded

- [x] local filesystem projection adapter는 후속 태스크로 넘긴다.
- [x] desktop command와 React UI를 변경하지 않는다.
- [x] search/link/graph/attachment projection fanout을 실행하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `CurrentDocumentRevisionProjection`은 `CurrentDocumentRecord`, `VersionId`, 양수 `DocumentRevisionNumber`를 보유한다.
- [x] projection의 document identity는 metadata와 snapshot 일치 검증을 통과한 record에서만 생성한다.
- [x] 입력은 committed `VersionRecord`와 기존 문서 경로이며 출력은 typed projection outcome이다.
- [x] revision이 없는 legacy record 또는 잘못된 path는 외부 write 전에 `InvalidInput`으로 실패한다.

### Functional Unit 2

- [x] writer는 새 revision 적용을 `Applied`, 동일 version/revision 재적용을 `AlreadyCurrent`로 반환한다.
- [x] 더 낮은 revision은 `StaleRevision`, 같은 revision의 다른 version은 `RevisionConflict`로 거부할 수 있어야 한다.
- [x] storage 장애와 corrupted projection을 별도 오류로 보존한다.
- [x] usecase는 writer 오류를 안정적인 error code로 매핑한다.

### Functional Unit 3

- [x] 제목은 별도 입력을 받지 않고 version body의 첫 번째 물리적 Markdown line에서 파생한다.
- [x] path와 body는 변경 없이 current record에 전달한다.
- [x] attachment snapshot은 current document record의 책임이 아니므로 이 태스크에서 변형하거나 복제하지 않는다.
- [x] raw body, path, version ID를 로그로 출력하지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 port와 usecase 및 해당 단위 테스트다.
- [x] Domain의 제목 파생 규칙을 재사용하고 UI 또는 filesystem 타입을 도입하지 않는다.
- [x] UseCase는 typed input/output을 갖고 concrete repository에 의존하지 않는다.
- [x] 외부 저장은 `CurrentDocumentRevisionProjectionWriter` 포트 뒤에서만 요청한다.
- [x] 의존 방향은 `Adapter -> UseCase -> Domain/Port`를 유지한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 조회를 추가하지 않는다.

## 6. Configuration Rules

- [x] 새 환경 변수나 외부 설정 파일을 추가하지 않는다.
- [x] body는 이미 검증된 version snapshot 값을 사용한다.
- [x] path는 명시적 input으로 전달하고 process 중간에 재조회하지 않는다.
- [x] runtime 설정 mutation을 추가하지 않는다.
- [x] 테스트는 환경 변수를 변경하지 않는다.
- [x] local adapter 정책은 constructor injection으로 넘기는 후속 범위로 둔다.

## 7. Logging Requirements

### Product Log

- [x] 이 순수 orchestration 태스크에서 Product Log를 추가하지 않는다.
- [x] 상위 recovery workflow가 `Applied`, `AlreadyCurrent`, stable error category를 상태 전이에 사용하게 한다.
- [x] 본문, 제목, path, internal version ID를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 활성화 시 projection kind, masked identity, revision ordinal, outcome만 허용한다.
- [x] 기본 비활성과 만료 정책은 기존 규칙을 유지한다.
- [x] 원문 payload는 금지한다.

### Development Log

- [x] fake writer의 captured projection assertion으로 대체한다.
- [x] 임시 print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] 이 태스크는 단일 projection write decision이므로 별도 장기 상태머신을 추가하지 않는다.
- [x] 결과 상태는 `Applied`와 `AlreadyCurrent`로 명시한다.
- [x] 실패 상태는 `InvalidInput`, `StaleRevision`, `RevisionConflict`, `StorageUnavailable`, `CorruptedProjection`으로 구분한다.
- [x] 같은 입력과 같은 저장 상태의 재실행은 `AlreadyCurrent`를 반환하는 멱등 계약을 둔다.
- [x] 복구 journal의 projection step 전이는 후속 runtime 조립 태스크에서 연결한다.
- [x] boolean progress flag를 도입하지 않는다.

## 9. TDD Plan

- [x] projection contract가 존재하지 않아 compile 실패하는 테스트를 먼저 작성한다.
- [x] body 첫 줄 제목, path/body/version/revision 전달 정상 테스트를 작성한다.
- [x] `AlreadyCurrent` 결과 보존 테스트를 작성한다.
- [x] legacy revision과 invalid path가 writer 호출 전 실패하는 테스트를 작성한다.
- [x] stale/conflict/storage/corruption 오류의 stable code 매핑 테스트를 작성한다.
- [x] fake writer로 외부 의존성을 대체한다.
- [x] 설정 전달 테스트는 새 설정이 없어 불필요함을 기록한다.
- [x] 로그 검증은 logger를 추가하지 않고 source/output에 payload가 없음을 확인한다.
- [x] 별도 상태 전이 테스트 대신 typed outcome/error 테스트를 사용한다.
- [x] 최소 구현 후 관련 usecase 회귀를 실행한다.
- [x] rustfmt와 diff 검증을 실행한다.

## 10. Implementation Checklist

- [x] usecase test를 먼저 추가한다.
- [x] RED compile failure를 확인한다.
- [x] projection value/outcome/error/writer port를 추가한다.
- [x] projection usecase input/output/error를 추가한다.
- [x] 첫 줄 제목 파생과 record 조립을 구현한다.
- [x] writer 결과와 오류를 손실 없이 매핑한다.
- [x] port/usecase module을 export한다.
- [x] targeted test를 통과시킨다.
- [x] 관련 회귀와 architecture source scan을 실행한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] targeted 및 관련 회귀 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성됐다.
- [x] Domain이 외부 framework에 의존하지 않는다.
- [x] UseCase가 명시적 입력과 출력을 가진다.
- [x] 외부 I/O가 port 뒤에만 있다.
- [x] 환경 값 재조회 또는 전역 설정이 없다.
- [x] 로그 정책을 위반하는 출력이 없다.
- [x] stale/conflict/idempotent 결과가 명시적 타입으로 표현된다.
- [x] 기능 변경과 무관한 리팩터링을 섞지 않았다.

## 12. Completion Report

- [x] current record와 version/revision identity를 묶는 projection value, writer outcome/error port, 첫 줄 제목을 파생하는 projection usecase를 구현했다.
- [x] `crates/cabinet-ports/src/current_document_revision_projection.rs`, `crates/cabinet-usecases/src/project_current_document_revision.rs`, `crates/cabinet-usecases/tests/project_current_document_revision_tests.rs`와 양 crate module export를 생성·수정했다.
- [x] RED는 port/usecase module 부재 compile failure로 확인했다. GREEN targeted 4개와 create/update/commit 포함 회귀 24개가 통과했고 ports/usecases library check, source boundary scan, `git diff --check`도 통과했다.
- [x] `# 변경된 제목` 첫 줄이 `변경된 제목`으로 파생되고 path/body/version/revision 2가 fake writer에 손실 없이 전달됨을 assertion으로 확인했다.
- [x] `AlreadyCurrent`가 출력에 보존되고 legacy revision/invalid path는 write 전 실패하며 stale/conflict/storage/corruption이 각 stable code로 매핑됨을 확인했다.
- [x] 잔여 위험은 local durable writer와 desktop runtime이 아직 이 port를 구현·사용하지 않는다는 점이다. 구형 `authoring-current` data를 무손실 migration해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] local revision projection adapter를 최우선 후속 작업으로 선택했다.
- [x] 다음 기능을 pointer guard, durable current write, restart/stale 검증의 3개 단위로 제한했다.
- [x] stale write 무변경과 restart readback을 필수 검증으로 둔다.
- [x] projection write와 desktop transport 변경을 같은 태스크에 섞지 않는다.
- [x] `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task037.md`로 결정했다.
- [x] task036 완료 후에만 task037을 생성한다.
- [x] task037 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] current record가 committed version body/title을 표현할 수 없으면 중지한다.
- [ ] revision identity를 port 경계에서 보존할 수 없으면 중지한다.
- [ ] 기존 공개 계약을 데이터 손실 방식으로 바꿔야 하면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
