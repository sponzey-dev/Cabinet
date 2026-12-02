# Task 071. Authoritative restore revision usecase

## 1. Task Purpose
- [x] 복원 적용을 legacy document overwrite가 아니라 guarded revision commit으로 표현한다.
- [x] `.tasks/plan.md` Phase 4의 stale guard, server-generated revision metadata, idempotent operation 목표에 기여한다.
- [x] 완료 후 core usecase는 대상 snapshot을 새 revision으로 commit하고 새 version identity를 호출자에게 반환해야 한다.

## 2. Current Context
- [x] Task 070은 authoritative pointer에서 expected-current와 rich preview diff를 반환한다.
- [x] 실제 restore command는 아직 client-generated version/snapshot identity와 legacy store를 사용한다.
- [x] create/update/attachment mutation에는 fingerprint, journal, guarded commit, metadata port가 이미 존재한다.
- [x] 이번 태스크는 core usecase만 다루며 native command와 UI는 후속 태스크로 분리한다.

## 3. Scope
### Included
- [x] `RestoreDocumentRevisionInput/Output/Error/Usecase`를 정의한다.
- [x] target snapshot을 읽고 `DocumentMutationKind::Restore` identity와 fingerprint를 만든다.
- [x] journal replay, expected-current CAS conflict, metadata generation, attachment state 보존을 테스트한다.
### Excluded
- [x] 로컬 filesystem runtime 조립과 Tauri DTO 변경은 후속 태스크로 넘긴다.
- [x] projection 재구축과 Product Log state transition은 후속 태스크로 넘긴다.
- [x] restore dialog UI 변경은 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 operation/workspace/document/target/expected-current/author/summary만 받는다.
- [x] 대상 version이 없거나 다른 문서에 속하면 stable typed error를 반환한다.
- [x] version ID와 snapshot reference는 metadata port에서 생성하고 presentation input으로 받지 않는다.
### Functional Unit 2
- [x] 대상 snapshot의 body와 `Known/LegacyUnknown` attachment state를 새 revision에 그대로 기록한다.
- [x] operation identity는 Restore kind와 expected-current guard를 포함한다.
- [x] mutation fingerprint는 동일 operation 재시도와 다른 target/content 요청을 구분한다.
### Functional Unit 3
- [x] guarded commit conflict는 current를 변경하지 않고 `CommitConflict`를 반환한다.
- [x] 동일 operation replay는 새 revision을 추가하지 않고 기존 결과를 반환한다.
- [x] journal/commit 복구 필요 상태를 typed error로 보존한다.

## 5. Architecture Notes
- [x] 변경 계층은 usecase와 usecase test로 제한한다.
- [x] usecase는 domain value와 ports에만 의존한다.
- [x] version read, fingerprint, metadata, commit, journal은 모두 주입 port로 접근한다.
- [x] filesystem, clock, UUID, 환경 변수, UI 타입을 직접 접근하지 않는다.
- [x] restore 규칙은 adapter나 controller에 복제하지 않는다.

## 6. Configuration Rules
- [x] 새 외부 설정과 환경 변수를 추가하지 않는다.
- [x] body policy가 필요하면 생성자에서 불변 값으로 받는다.
- [x] 런타임 중 설정 재조회나 변경을 만들지 않는다.

## 7. Logging Requirements
### Product Log
- [x] core usecase는 logger를 직접 호출하지 않고 후속 orchestration이 상태 전이에 맞춰 기록하게 한다.
- [x] 본문, 제목, 첨부 label, version raw token을 로그 이벤트에 넣지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] fake port 호출은 테스트 assertion으로 검증하고 개발 로그에 의존하지 않는다.

## 8. State Machine Requirements
- [x] 이번 usecase는 journal의 `Claimed -> Committed/Failed` 상태 계약을 재사용한다.
- [x] boolean flag 조합을 추가하지 않는다.
- [x] conflict와 recovery-required를 별도 typed result로 유지한다.

## 9. TDD Plan
- [x] 정상 restore가 대상 body/attachment를 새 revision으로 commit하는 실패 테스트를 먼저 작성한다.
- [x] stale expected-current conflict와 무변경 테스트를 먼저 작성한다.
- [x] 동일 operation replay와 operation identity conflict 테스트를 먼저 작성한다.
- [x] missing target, malformed input, metadata/journal/commit failure mapping을 테스트한다.
- [x] fake reader/generator/commit/journal로 모든 외부 의존성을 대체한다.

## 10. Implementation Checklist
- [x] 테스트 파일과 fake port를 먼저 작성하고 RED를 확인한다.
- [x] 최소 usecase/input/output/error 구현을 작성한다.
- [x] attachment state와 target body 보존을 구현한다.
- [x] fingerprint와 journal replay 계약을 연결한다.
- [x] commit error mapping과 경계값을 구현한다.
- [x] module export와 rustfmt를 적용한다.
- [x] focused test와 관련 commit/journal 회귀 테스트를 실행한다.

## 11. Validation Checklist
- [x] 도메인/usecase가 외부 framework에 의존하지 않는다.
- [x] 입력과 출력이 명시적이며 client-generated version metadata가 없다.
- [x] stale restore가 새 revision이나 current mutation을 만들지 않는다.
- [x] 대상 attachment state가 `Known/LegacyUnknown` 구분을 잃지 않는다.
- [x] 동일 operation replay가 멱등적이다.
- [x] 테스트 더블로 모든 외부 의존성을 대체한다.
- [x] 환경 값과 전역 mutable state를 사용하지 않는다.

## 12. Completion Report
- [x] 수행한 변경과 파일을 기록한다.
- [x] RED/GREEN 테스트 명령과 결과를 기록한다.
- [x] error mapping과 replay/conflict 검증 결과를 기록한다.
- [x] native runtime과 projection 후속 범위를 기록한다.

### Verified Result

- [x] RED: restore module 부재로 신규 usecase 테스트가 컴파일 실패함을 확인했다.
- [x] GREEN: target snapshot read, Restore fingerprint/identity, internal metadata generation, journal replay, guarded commit을 구현했다.
- [x] 대상 snapshot의 normalized body와 Known/LegacyUnknown attachment state가 새 revision에 보존된다.
- [x] 검증: restore usecase 3/3, commit journal 12/12, attachment mutation 7/7, update revision 4/4 통과.
- [x] git diff --check가 통과했다.
- [x] 남은 범위: local runtime 조립, current/attachment projection, native/client restore command 전환이 필요하다.

## 13. Next Task Decision Hook
- [x] `.tasks/plan.md` Phase 4 완료 여부를 확인한다.
- [x] 미달성이면 local restore runtime과 native command wiring을 다음 태스크로 정의한다.
- [x] 다음 태스크를 생성한 뒤 즉시 실행한다.

## 14. Stop Conditions
- [ ] target snapshot을 authoritative reader로 읽을 수 없다.
- [ ] Restore mutation kind가 guarded commit 계약과 호환되지 않는다.
- [ ] journal replay를 안전하게 표현할 수 없다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.

