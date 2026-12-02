# Task 069. Authoritative restore preview usecase

## 1. Task Purpose
- [x] restore preview가 client 제공 expected-current가 아니라 authoritative current pointer를 읽게 한다.
- [x] `.tasks/plan.md` Phase 4/5의 authoritative preview, stale restore guard와 attachment-aware preview 기반을 만든다.
- [x] 완료 후 preview output은 expected current, target, body/title hunk, attachment delta를 하나의 read-only 결과로 제공해야 한다.

## 2. Current Context
- [x] 기존 `PreviewDocumentRestoreUsecase`는 legacy current document repository를 읽고 attachment delta를 반환하지 않는다.
- [x] native authoring runtime은 client가 보낸 expected current token을 preview response에 그대로 복사한다.
- [x] `CompareAuthoritativeDocumentRevisionsUsecase`는 current pointer와 committed records에서 body/title/attachment diff를 이미 산출한다.
- [x] Task 068에서 version diff UI까지 연결했지만 restore preview는 변경 줄 수만 표시한다.

## 3. Scope
### Included
- [x] restore-specific input/output/error 계약을 추가한다.
- [x] authoritative compare 유스케이스를 조합해 expected current와 target을 산출한다.
- [x] Complete/TooLarge, attachment known/legacy, pointer/storage failure를 테스트한다.
### Excluded
- [x] native DTO/client transport 교체는 다음 태스크로 넘긴다.
- [x] restore write/CAS/journal 구현은 후속 태스크로 넘긴다.
- [x] asset binary availability 판정은 adapter 조립 단계로 넘긴다.

## 4. Functional Units
### Functional Unit 1
- [x] input은 workspace/document/target version만 받으며 expected current를 받지 않는다.
- [x] output은 authoritative expected current와 target identity를 제공한다.
- [x] invalid/missing/corrupt/storage error를 stable restore preview error로 mapping한다.
### Functional Unit 2
- [x] output은 body/title diff computation과 attachment delta를 함께 보존한다.
- [x] legacy attachment snapshot은 `LegacyUnknown`을 유지한다.
- [x] sync limit 초과는 오류로 숨기지 않고 `TooLarge` computation으로 유지한다.

## 5. Architecture Notes
- [x] usecase는 pointer/committed record port에만 의존한다.
- [x] filesystem, UI, transport 타입을 import하지 않는다.
- [x] 기존 authoritative compare를 조합하고 diff 규칙을 복제하지 않는다.
- [x] output token은 adapter에서 opaque action token으로만 취급한다.

## 6. Configuration Rules
- [x] diff policy는 constructor로 명시적으로 주입한다.
- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] runtime 중 policy를 재조회하거나 변경하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] read-only preview 성공 로그를 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] fake pointer/record 호출 횟수는 테스트 assertion으로만 검증한다.

## 8. State Machine Requirements
- [x] 이 순수 read-only query는 side effect/retry 상태머신을 추가하지 않는다.
- [x] 결과 상태는 `Complete`와 `TooLarge` typed computation으로 표현한다.
- [x] 복원 write 상태머신과 혼합하지 않는다.

## 9. TDD Plan
- [x] client expected token 없이 pointer-derived output을 검증하는 RED 테스트를 먼저 작성한다.
- [x] attachment known/legacy와 TooLarge RED 테스트를 작성한다.
- [x] pointer/record failure mapping RED 테스트를 작성한다.
- [x] 최소 wrapper usecase를 구현하고 관련 Rust 테스트와 clippy/diff check를 실행한다.

## 10. Implementation Checklist
- [x] usecase 테스트를 먼저 추가하고 RED를 확인한다.
- [x] input/output/error와 constructor를 구현한다.
- [x] authoritative compare composition을 구현한다.
- [x] module export와 관련 테스트를 완료한다.
- [x] 후속 native wiring 제약을 기록한다.

## 11. Validation Checklist
- [x] input에 expected-current 필드가 없다.
- [x] pointer를 정확히 한 번 읽고 committed record 두 개만 읽는다.
- [x] output expected current는 pointer 값과 같다.
- [x] attachment delta와 TooLarge가 손실되지 않는다.
- [x] 외부 framework/filesystem 의존이 없다.

## 12. Completion Report
- [x] 변경 파일과 계약을 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] native/client/restore write 후속 범위를 기록한다.

### Verified Result

- 구현: client expected-current 입력이 없는 authoritative restore preview input/output/error와 pointer/committed-record 조합 유스케이스를 추가했다.
- 결과: expected current와 target, `Complete/TooLarge` body-title computation, known/legacy attachment delta가 한 결과로 유지된다.
- RED: 모듈 부재 compile failure를 확인했다.
- GREEN: 신규 3/3, 기존 authoritative diff 6/6, 변경 파일 rustfmt, `git diff --check` 통과.
- 제한: package strict clippy는 기존 unrelated warning 64건 때문에 실패했다. 이번 신규 모듈의 테스트/format은 통과했다.
- 후속: native preview를 authoritative store에 연결하고 client 제공 expected-current를 request에서 제거해야 한다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 authoritative preview native/client wiring을 다음 태스크로 정의한다.
- [x] 실제 결과를 기준으로 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] authoritative pointer/committed reader port가 없다.
- [ ] 기존 compare 계약을 안전하게 조합할 수 없다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.

