# Task 018. 로컬 revision number 영속화와 이관

## 1. Task Purpose

- [x] assigned revision number를 local entry 파일에 보존하고 legacy history를 oldest-to-newest 순서로 이관한다.
- [x] `.tasks/plan.md` Phase 2의 stable revision label과 idempotent migration 목표에 기여한다.
- [x] 완료 후 재시작과 pagination 뒤에도 번호가 안정적이고 migration 재실행은 파일을 중복 변경하지 않아야 한다.

## 2. Current Context

- [x] task017에서 non-zero revision value와 explicit legacy/assigned 상태를 완성했다.
- [x] current local entry serializer/parser는 revision number를 읽거나 쓰지 않는다.
- [x] 기존 migration runner는 version ledger 기록만 수행하고 실제 fixture 변환 callback이 없다.
- [x] 이번 태스크는 검증 가능한 local migrator 실행 계약을 만들고 composition-root bootstrap 연결은 후속으로 분리한다.

## 3. Scope

### Included

- [x] assigned revision number를 entry serializer/parser에서 additive field로 round-trip한다.
- [x] 모든 local history를 oldest-to-newest로 사전 검증하고 legacy entry에 position 기반 번호를 할당한다.
- [x] mixed valid state와 migration 재실행을 지원하고 invalid numbering/history를 쓰기 전에 거부한다.

### Excluded

- [x] app bootstrap/composition root에서 migrator를 호출하지 않는다.
- [x] 공통 migration runner의 callback 구조를 변경하지 않는다.
- [x] commit-time next revision concurrency allocation을 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] entry file의 optional `revision_number`를 assigned state와 round-trip한다.
- [x] 입력은 VersionEntry이고 출력은 additive metadata 또는 parsed entry다.
- [x] assigned number가 restart 뒤 유지되고 field 없는 entry가 LegacyUnassigned면 성공이다.
- [x] missing field를 0 또는 1로 임의 해석하면 실패다.

### Functional Unit 2

- [x] history 파일 순서 index+1을 expected revision으로 사용해 legacy entry migration plan을 만든다.
- [x] 입력은 local version root이고 출력은 변경 대상 plan/report 또는 typed store error다.
- [x] 모든 문서를 쓰기 전에 검증하고 assigned 번호가 expected와 일치하면 성공이다.
- [x] directory 정렬, timestamp, opaque version ID로 순서를 추론하면 실패다.

### Functional Unit 3

- [x] validated migration plan을 atomic entry replacement로 적용하고 재실행 시 zero-change report를 반환한다.
- [x] 입력은 preflight plan이고 출력은 scanned/assigned count report다.
- [x] partial valid migration을 이어서 완료하고 두 번째 실행이 파일 내용을 바꾸지 않으면 성공이다.
- [x] invalid fixture 일부를 쓴 뒤 실패하거나 기존 created-at/attachment sidecar/body를 변경하면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 local version store infrastructure adapter와 adapter tests다.
- [x] migration order는 persisted history sequence를 사용하고 domain은 filesystem을 알지 않는다.
- [x] adapter parser가 entry schema와 domain state를 mapping한다.
- [x] filesystem scan/write는 adapter 경계 안에 둔다.
- [x] preflight와 apply를 분리해 invalid fixture에서 write side effect를 막는다.
- [x] 전역 counter, hidden clock, process environment를 사용하지 않는다.

## 6. Configuration Rules

- [x] 번호 시작값과 history 순서 규칙은 domain/plan 계약으로 고정한다.
- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] migration root는 LocalVersionStore 생성자에서 이미 주입된 path를 사용한다.
- [x] process 중간에 root나 numbering 정책을 변경하지 않는다.
- [x] 테스트는 temp root fixture를 명시적으로 생성한다.
- [x] bootstrap 호출 여부는 후속 composition-root 태스크에서 고정한다.

## 7. Logging Requirements

### Product Log

- [x] migrator 내부에서 직접 로그를 추가하지 않는다.
- [x] report는 scanned document/entry와 assigned count만 노출한다.
- [x] version ID, path, title, body, attachment label을 report에 넣지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] entry/history 원문 dump를 금지한다.
- [x] 향후 진단은 count/range/error code만 사용해야 한다.
- [x] 활성화/만료 정책을 변경하지 않는다.

### Development Log

- [x] fixture assertion과 before/after bytes 비교로 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] migration 절차는 기존 AGENTS migration 상태머신에 연결 가능한 preflight/apply 결과를 만든다.
- [x] 내부 단계는 `Scanning -> Validating -> Applying -> Completed`이며 오류는 apply 전 `Failed`로 반환한다.
- [x] boolean migrated flag를 entry에 추가하지 않는다.
- [x] entry 상태는 LegacyUnassigned 또는 Assigned만 사용한다.
- [x] assigned mismatch는 overwrite하지 않고 failure다.
- [x] 재실행은 같은 입력에서 zero-change Completed 결과를 낸다.
- [x] bootstrap 상태머신 연결은 후속 태스크에서 수행한다.

## 9. TDD Plan

- [x] assigned entry append/restart round-trip 실패 테스트를 먼저 작성한다.
- [x] field 없는 legacy parser 테스트를 유지한다.
- [x] 3-entry oldest-to-newest migration 테스트를 작성한다.
- [x] migration 재실행 zero-change와 byte-stable 테스트를 작성한다.
- [x] partially assigned valid fixture 이어가기 테스트를 작성한다.
- [x] duplicate/out-of-order/mismatched assigned number preflight failure 테스트를 작성한다.
- [x] invalid fixture에서 어떤 entry도 변경되지 않는 테스트를 작성한다.
- [x] body/attachment sidecar 불변 테스트를 작성한다.
- [x] 실패 확인 후 최소 parser/plan/apply/report를 구현한다.
- [x] 통과 후 filesystem traversal/parser 중복을 정리한다.

## 10. Implementation Checklist

- [x] local migration 테스트를 먼저 작성한다.
- [x] revision persistence/migrator 부재로 실패하는지 확인한다.
- [x] entry serializer/parser optional revision field를 구현한다.
- [x] immutable migration report를 구현한다.
- [x] all-root preflight traversal과 validation을 구현한다.
- [x] atomic apply와 idempotent skip을 구현한다.
- [x] invalid fixture no-write guard를 구현한다.
- [x] body/sidecar/history를 변경하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] local store/domain/port/usecase 회귀를 실행한다.

## 11. Validation Checklist

- [x] assigned revision이 append/restart 뒤 유지된다.
- [x] legacy missing field가 LegacyUnassigned다.
- [x] history oldest-to-newest로 1..N이 할당된다.
- [x] valid mixed state를 이어서 완료한다.
- [x] mismatched/duplicate/out-of-order state가 preflight에서 거부된다.
- [x] 실패 fixture에서 어떤 entry도 변경되지 않는다.
- [x] 재실행 report가 assigned 0이고 파일 bytes가 같다.
- [x] body/attachment sidecar/history와 민감 로그가 변경되지 않는다.
- [x] 기능이 local migration adapter 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] local entry serializer/parser가 optional `revision_number`를 additive field로 round-trip하고 field 부재는 LegacyUnassigned로 유지하게 했다.
- [x] `migrate_revision_numbers`는 모든 workspace/document history를 읽고 history index+1을 expected number로 계산한다.
- [x] 전체 root를 preflight해 entry identity와 기존 assigned number를 검증한 뒤 legacy entry만 atomic replacement로 기록한다.
- [x] migration report는 scanned document/entry와 assigned count만 노출하고 path/version/body 정보를 포함하지 않는다.
- [x] local version store 구현과 테스트를 수정했다.
- [x] migrator 부재로 발생한 4개 컴파일 오류를 먼저 확인한 뒤 local store 12개 테스트를 통과시켰다.
- [x] domain 6개, port 8개, history usecase 3개, version usecase 3개 회귀 테스트와 boundary scan, `git diff --check`를 통과시켰다.
- [x] legacy 3-entry, valid partial assignment, mismatch no-write, rerun zero-change/byte-stable 경계를 검증했다.
- [x] migration 전후 history/body/attachment sidecar bytes가 동일하고 entry metadata만 확장됨을 검증했다.
- [x] migrator는 아직 desktop startup에 연결되지 않았고 새 append의 next-number allocation도 후속으로 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 startup 연결, commit-time allocation과 이후 Phase 2~8 목표가 남아 있어 미달성임을 확인했다.
- [x] 목표 미달성이므로 루프를 계속한다.
- [x] 명시적 migrator가 호출되지 않으면 실제 앱에서 legacy 번호가 남는 문제를 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 desktop runtime startup migration, append next-number allocation, startup failure mapping의 기능 3개로 제한한다.
- [x] clean start, legacy restart, immediate new history number, mismatch startup failure 테스트를 포함한다.
- [x] migration/allocation을 adapter/composition root에 유지하므로 `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task019.md`로 결정했다.
- [x] task018 완료 후 task019를 생성한다.
- [x] task019 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] history 순서로 deterministic number를 만들 수 없으면 중지한다.
- [ ] invalid fixture no-write를 검증할 수 없으면 중지한다.
- [ ] migration이 domain에서 filesystem을 요구하면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
