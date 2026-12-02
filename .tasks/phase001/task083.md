# Task 083. 백그라운드 diff authoritative 계약 정렬

## 1. Task Purpose

- [x] 기존 process-local diff operation이 현재 제품의 authoritative version pointer와 committed version record를 읽도록 범위를 확정한다.
- [x] `.tasks/plan.md` Phase 1, 3, 5, 8의 대형 diff polling 기반을 첨부 관계까지 보존하는 결과 계약으로 만든다.
- [x] 완료 후 background worker와 동기 compare가 같은 본문, 제목, 첨부 diff 의미를 반환해야 한다.

## 2. Current Context

- [x] Task 082에서 200개 이력 DOM을 50개 창으로 제한하고 keyboard focus와 compare selection을 검증했다.
- [x] 도메인 상태머신, start/status/cancel/run 유스케이스와 process-local registry는 존재한다.
- [x] 기존 worker는 legacy `DocumentRepository`/`VersionStore` query를 사용하고 완료 payload에 `DocumentDiffResult`만 저장해 첨부 diff를 잃는다.
- [x] 현재 데스크톱 동기 compare는 current version pointer, committed version record, attachment availability를 기준으로 동작한다.

## 3. Scope

### Included

- [x] operation completed payload를 authoritative compare output으로 교체한다.
- [x] worker가 `CurrentDocumentVersionPointerPort`와 `CommittedVersionRecordReader`를 통해 입력 snapshot을 읽게 한다.
- [x] status query가 version pair, 본문/제목 diff, attachment diff를 함께 반환하는지 계약 테스트로 검증한다.

### Excluded

- [x] Tauri command, TypeScript polling controller, React 진행 UI는 후속 태스크로 넘긴다.
- [x] registry 저장 방식을 durable job으로 변경하지 않는다.
- [x] background thread scheduling과 cancellation interrupt는 후속 데스크톱 runtime 조립 범위로 둔다.

## 4. Functional Units

### Functional Unit 1

- [x] `Completed` payload 입력은 authoritative compare output이다.
- [x] 출력에는 left/right version identity, body/title computation, attachment relation diff가 포함된다.
- [x] state/payload mismatch와 실패 code 검증은 기존 규칙을 유지한다.

### Functional Unit 2

- [x] worker 입력은 operation token이고 저장된 target을 authoritative compare input으로 변환한다.
- [x] 성공 시 `Accepted -> Running -> Completed`, 읽기/계산 실패 시 `Running -> Failed`를 유지한다.
- [x] final CAS conflict가 cancellation을 덮어쓰지 않는다.

### Functional Unit 3

- [x] status는 terminal completed payload를 손실 없이 반환한다.
- [x] unknown process-local token은 `Expired`로 반환한다.
- [x] operation token과 문서/version identity는 사용자 문구나 로그가 아니라 경계 callback/DTO에서만 사용한다.

## 5. Architecture Notes

- [x] Domain 상태머신과 registry port는 외부 프레임워크에 의존하지 않는다.
- [x] Usecase는 pointer/committed-record port에만 의존하고 파일시스템을 직접 읽지 않는다.
- [x] authoritative compare usecase를 재사용하며 diff 규칙을 worker에 복제하지 않는다.
- [x] adapter registry는 payload를 opaque usecase 값으로 저장하고 도메인 결정을 하지 않는다.
- [x] Tidy First가 필요한 타입 이름/fixture 정리는 동작 변경과 구분한다.

## 6. Configuration Rules

- [x] 새 환경 변수나 외부 설정 파일을 추가하지 않는다.
- [x] background 계산 한계는 composition root가 불변 `DiffPolicy`로 주입할 수 있게 유지한다.
- [x] 런타임 중 정책을 재조회하거나 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 기존 stable event `document.diff.background.*`만 유지하고 본문, 제목, 파일명, raw identity를 기록하지 않는다.
- [x] 상태 전이 실패는 안정적인 error code로만 표현한다.

### Field Debug Log

- [x] 이 태스크에서 Field Debug sink를 추가하지 않는다.
- [x] 향후 허용 정보는 상태, line-count bucket, elapsed bucket으로 제한한다.

### Development Log

- [x] 테스트 assertion으로 payload 계약을 검증하고 production Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 상태는 `Accepted, Running, Completed, Cancelled, Expired, Failed`를 유지한다.
- [x] 이벤트는 `Start, Complete, Cancel, Expire, Fail`을 유지한다.
- [x] payload 교체 후에도 terminal state 재실행과 cancellation CAS 경계를 테스트한다.
- [x] boolean flag 조합을 추가하지 않는다.

## 9. TDD Plan

- [x] authoritative current-to-version 완료 payload의 version pair와 attachment diff를 검증하는 실패 테스트를 먼저 작성한다.
- [x] version-to-version worker가 pointer를 읽지 않는 테스트를 작성한다.
- [x] missing pointer/record, TooLarge background policy, final CAS conflict 실패 경로를 작성한다.
- [x] 최소 타입/worker 변경으로 테스트를 통과시킨다.
- [x] usecase, adapter registry, 기존 authoritative/sync diff 회귀 테스트를 실행한다.

## 10. Implementation Checklist

- [x] 기존 operation 테스트를 authoritative fake port로 전환해 RED를 확인한다.
- [x] completed payload와 status output 타입을 변경한다.
- [x] worker를 authoritative compare usecase에 연결한다.
- [x] stable error code와 retryability를 보존한다.
- [x] registry clone/CAS 계약을 재검증한다.
- [x] 관련 Rust 테스트 34개, 변경 파일 rustfmt check와 diff check를 실행했다. 전체 workspace fmt는 기존 Task 081 파일의 포맷 차이 때문에 별도 실패로 남겼다.

## 11. Validation Checklist

- [x] background와 synchronous compare가 동일 입력에서 같은 body/title/attachment 의미를 가진다.
- [x] current-to-version은 pointer를 한 번 읽고 version pair는 pointer를 읽지 않는다.
- [x] 외부 I/O는 port 구현 뒤에만 있다.
- [x] 완료 payload가 첨부 관계를 유실하지 않는다.
- [x] 취소된 operation을 늦은 worker 결과가 덮어쓰지 않는다.
- [x] Product Log에 원문과 raw identity가 없다.
- [x] 관련 테스트와 선택적 formatting 검사가 통과한다.

## 12. Completion Report

- [x] `Completed` payload와 status result를 `CompareAuthoritativeDocumentRevisionsOutput`으로 바꾸고 worker 입력 port를 current pointer/committed record reader로 교체했다. 상태머신, registry, CAS 계약은 변경하지 않았다.
- [x] RED에서 legacy repository trait 요구와 첨부 결과 부재를 확인했다. GREEN에서 operation 16개, process-local registry 5개, authoritative/sync diff 13개 등 직접 관련 테스트 34개가 통과했다. 변경 파일 rustfmt/diff 검사도 통과했다.
- [x] 다음 범위는 macOS composition root의 registry/ID generator/background worker 조립, Tauri start/status/cancel DTO와 TypeScript bridge다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표는 데스크톱 background runtime, UI와 최종 release gate가 남아 있어 아직 달성되지 않았다.
- [x] authoritative operation 계약이 검증됐으므로 다음 태스크에서 macOS Tauri start/status/cancel/runtime bridge를 연결한다.
- [x] 다음 태스크를 native runtime, command DTO, composition root라는 3개 기능과 독립 review 범위로 제한한다.
- [x] blocker가 없으므로 Task 084를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] authoritative output을 operation payload로 저장하면 계층 순환 의존성이 생긴다.
- [ ] 기존 registry CAS가 cancellation을 보존할 수 없다.
- [ ] 동기 compare와 background compare의 정책 차이를 명시적으로 주입할 수 없다.
- [ ] 테스트 환경에서 committed version/pointer port를 대체할 수 없다.
