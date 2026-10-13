# Task 032. Local revision fingerprint and metadata adapters

## 1. Task Purpose

- [x] task031의 create revision usecase를 실제 로컬 앱 composition에서 사용할 수 있도록 fingerprint, version/snapshot ID, clock, revision allocator 어댑터를 제공한다.
- [x] `.tasks/plan.md` Phase 2의 내부 metadata 생성과 restart-safe monotonic revision 계약에 기여한다.
- [x] 완료 후 concrete 외부 의존성은 adapter에만 있고 usecase는 같은 port 계약을 유지해야 한다.

## 2. Current Context

- [x] fingerprint와 metadata source는 fake로만 검증되어 local implementation이 없다.
- [x] local version store는 history entry revision을 저장하지만 expected-current 기반 allocator port를 구현하지 않는다.
- [x] current pointer와 history는 각각 교체 가능한 port로 이미 분리되어 있다.
- [x] local adapter crate에는 SHA-256과 JSON serializer 의존성이 존재한다.

## 3. Scope

### Included

- [x] canonical structured payload를 SHA-256 fingerprint로 만드는 local adapter를 구현한다.
- [x] collision-resistant version ID, derived snapshot ref, system epoch clock adapter를 구현한다.
- [x] current pointer와 paged history로 expected-current를 검증하고 다음 revision을 할당하는 adapter를 구현한다.

### Excluded

- [x] desktop composition과 command transport를 변경하지 않는다.
- [x] update revision usecase를 구현하지 않는다.
- [x] 외부 ID/clock 서비스나 설정 파일을 추가하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] fingerprint canonical form은 mutation kind, workspace/document, expected-current, normalized body, author, summary, attachment state/reference를 포함한다.
- [x] 같은 typed input은 adapter 재생성 뒤에도 같은 digest를 반환한다.
- [x] body/author/expected-current/attachment 중 하나가 바뀌면 digest가 달라진다.
- [x] digest는 `sha256:` prefix와 lowercase hex만 포함하고 payload 원문을 노출하지 않는다.

### Functional Unit 2

- [x] version ID는 process/restart 간 충돌 가능성을 무시할 수 있는 random identity를 사용한다.
- [x] snapshot ref는 생성된 version ID에서 결정적으로 파생한다.
- [x] clock은 UNIX epoch millisecond의 positive 값을 반환한다.
- [x] generator는 환경 변수나 외부 설정을 읽지 않는다.

### Functional Unit 3

- [x] create MustNotExist는 current pointer 없음일 때 revision 1을 반환한다.
- [x] update MustMatch는 pointer가 expected와 같고 history entry revision이 지정됐을 때 `current + 1`을 반환한다.
- [x] pointer mismatch는 conflict, missing/corrupt history와 I/O 실패는 storage unavailable이다.
- [x] history pagination은 최대 100개 page를 반복하고 사용자-facing current query 경로에 영향을 주지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 local adapter와 adapter integration tests다.
- [x] SHA/UUID/system time/JSON/history I/O는 adapter에만 존재한다.
- [x] allocator는 `CurrentDocumentVersionPointerPort`와 `VersionStore`에만 의존한다.
- [x] domain/usecase에는 concrete library type을 추가하지 않는다.
- [x] expected-current 검증 결과는 metadata port의 stable error로 mapping한다.
- [x] adapter는 전역 mutable generator state를 사용하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] local 기본값으로 즉시 동작한다.
- [x] algorithm/clock/prefix를 runtime 중간에 변경하지 않는다.
- [x] allocator dependency는 생성자 인자로 명시적으로 전달한다.
- [x] 테스트는 fake pointer/store로 실행하고 환경 변수를 바꾸지 않는다.
- [x] 수동 migration이나 user configuration을 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] adapter 내부에 Product Log를 추가하지 않는다.
- [x] digest와 internal IDs를 로그로 출력하지 않는다.
- [x] stable port error만 usecase로 반환한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 history page count만 제한적으로 허용한다.
- [x] body/summary/asset label/digest 원문을 기록하지 않는다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] 테스트 assertion으로 canonicalization과 pagination을 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] fingerprint와 ID/clock은 단순 동기 변환이므로 상태머신을 만들지 않는다.
- [x] allocator 흐름은 LoadingPointer -> ScanningHistory -> Allocated 또는 Conflict/Failed로 명시한다.
- [x] pointer mismatch 뒤 history를 읽지 않는다.
- [x] history scan은 found terminal에서 즉시 종료한다.
- [x] retry는 immutable store/pointer read에 한정하고 hidden mutation을 수행하지 않는다.
- [x] boolean flag 조합으로 오류를 은폐하지 않는다.

## 9. TDD Plan

- [x] deterministic fingerprint와 changed-field 테스트를 먼저 작성한다.
- [x] version ID uniqueness/snapshot derivation/positive clock 테스트를 작성한다.
- [x] create/update allocator 정상 테스트를 작성한다.
- [x] pointer mismatch/missing entry/legacy unassigned/overflow 오류 테스트를 작성한다.
- [x] 100개 초과 history pagination에서 expected version을 찾는 테스트를 작성한다.
- [x] fake pointer/store로 I/O를 대체한다.
- [x] RED 후 최소 adapter와 dependency를 추가한다.
- [x] 기존 local version/journal/commit 회귀를 실행한다.
- [x] source boundary와 diff 검증을 실행한다.
- [x] 통과 후 canonical serializer helper 중복을 정리한다.

## 10. Implementation Checklist

- [x] adapter tests를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] SHA-256 canonical fingerprint adapter를 구현한다.
- [x] version/snapshot/clock source를 구현한다.
- [x] expected-current revision allocator를 구현한다.
- [x] pagination과 error mapping을 구현한다.
- [x] 외부 설정/전역 상태를 추가하지 않는다.
- [x] 필요한 adapter dependency만 추가한다.
- [x] rustfmt/회귀/diff 검증을 실행한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] same input fingerprint가 restart-equivalent instance에서 같다.
- [x] changed payload fingerprint가 다르다.
- [x] fingerprint에 payload 원문이 없다.
- [x] version IDs가 연속 호출에서 다르다.
- [x] snapshot ref가 version ID와 일관된다.
- [x] clock이 positive epoch milliseconds다.
- [x] allocator가 expected pointer를 먼저 검증한다.
- [x] revision이 monotonic하고 overflow/corruption을 거부한다.
- [x] concrete dependency가 adapter 밖으로 누출되지 않는다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] 구현한 local adapter를 요약한다.
  - canonical JSON + SHA-256 fingerprint, UUID v4 version ID, derived snapshot ref, system epoch clock를 구현했다.
  - pointer를 먼저 검증하고 history를 100개 page로 탐색하는 revision allocator를 구현했다.
- [x] 생성/수정 파일과 dependency를 기록한다.
  - 생성: `local_document_mutation_fingerprint.rs`, `local_document_revision_metadata.rs`, adapter integration test.
  - 수정: adapter module export, `Cargo.toml`/`Cargo.lock`에 direct `uuid` v4 dependency, `.tasks/task032.md`.
- [x] RED/GREEN과 회귀 결과를 기록한다.
  - RED: 두 local adapter module 부재로 compile failure했다.
  - GREEN: local metadata adapter 4 passed.
  - 회귀: local version/preparation/publication 26 passed, create/metadata/commit usecase 20 passed, adapter lib check 통과.
- [x] canonicalization/pagination/error 증거를 기록한다.
  - CRLF/LF normalized body는 같은 digest이고 body/author/expected-current/attachment 변경은 다른 digest다.
  - 101번째 expected version을 두 page에서 찾아 revision 102를 반환했다.
  - pointer mismatch는 history read 없이 conflict, missing/legacy/overflow는 storage unavailable이다.
- [x] composition/update/projection 잔여 위험을 기록한다.
  - allocator read handle과 guarded commit write handle을 같은 local root에 조립하는 composition이 아직 없다.
  - update revision과 projection/desktop transport는 아직 새 adapters를 사용하지 않는다.
- [x] 후속 태스크 범위를 기록한다.
  - task033은 clean root에서 actual local create revision을 실행하고 restart replay와 changed-payload conflict를 검증한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 local create revision end-to-end composition을 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] clean workspace/restart/idempotent retry를 포함한다.
- [x] presentation 변경 없이 local core 흐름을 먼저 검증한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task033.md`로 결정한다.
- [x] task032 완료 후 task033을 생성한다.
- [x] task032 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] canonical fingerprint가 payload 원문 저장을 요구하면 중지한다.
- [ ] collision-resistant ID를 추가 설정 없이 생성할 수 없으면 중지한다.
- [ ] allocator가 pointer와 history 계약으로 검증될 수 없으면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
