# Task 047. Attachment snapshot mutation safety rules

## 1. Task Purpose

- [x] 문서 revision의 첨부 snapshot을 link/relabel/unlink하는 순수 전이 규칙을 정의한다.
- [x] `LegacyUnknown`을 빈 첨부 목록으로 오해해 데이터를 잃는 경로를 타입과 오류로 차단한다.
- [x] 후속 authoritative attachment revision commit이 재사용할 결정적 결과 계약을 만든다.

## 2. Current Context

- [x] Task 046으로 authoritative body diff와 compare UI가 연결됐다.
- [x] Version snapshot은 `Known`과 `LegacyUnknown` attachment state를 이미 구분한다.
- [x] Create/update revision은 attachment state를 생성하거나 보존하지만 link/unlink는 아직 revision을 생성하지 않는다.
- [x] Plan Phase 2는 attachment-only revision 전에 legacy-safe mutation 규칙을 요구한다.

## 3. Scope

### Included

- [x] Known snapshot의 link, relabel, unlink, no-op 전이를 구현한다.
- [x] LegacyUnknown은 명시적 current association baseline이 있을 때만 Known으로 승격한다.
- [x] 결과에 changed/no-change와 stable delta kind를 포함하고 결정적 정렬/중복 방지를 검증한다.

### Excluded

- [x] Version commit, operation journal, metadata generation은 다음 태스크로 넘긴다.
- [x] Association catalog 쓰기와 Tauri command는 다음 태스크로 넘긴다.
- [x] UI 첨부 panel과 attachment diff는 다루지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] Link는 없는 asset이면 `Linked`, 같은 label이면 `Unchanged`, 다른 label이면 `Relabeled`를 반환한다.
- [x] 결과 snapshot은 asset ID 기준으로 결정적 정렬되고 duplicate asset을 허용하지 않는다.
- [x] 입력 state를 직접 수정하지 않고 새 immutable 결과를 반환한다.

### Functional Unit 2

- [x] Unlink는 존재하는 asset이면 `Unlinked`, 없으면 `Unchanged`를 반환한다.
- [x] 다른 asset reference와 label은 그대로 보존한다.
- [x] 마지막 reference를 제거해도 `Known(empty)`를 유지한다.

### Functional Unit 3

- [x] LegacyUnknown에 baseline이 없으면 `LegacyBaselineRequired`로 실패한다.
- [x] 명시적 baseline이 있으면 그 전체 집합에 mutation을 적용해 `Known` 결과를 만든다.
- [x] invalid/duplicate baseline은 기존 attachment snapshot validation 오류로 거부한다.

## 5. Architecture Notes

- [x] 변경 계층은 domain과 domain unit tests로 제한한다.
- [x] filesystem, catalog, version store, logger, UI 타입에 의존하지 않는다.
- [x] 후속 usecase가 current association reader 결과를 baseline으로 명시적으로 전달한다.
- [x] state와 event를 입력받아 동일 입력에 동일 결과를 반환한다.
- [x] boolean flag 조합 대신 mutation/delta enum을 사용한다.
- [x] 외부 SDK 타입이나 직렬화 DTO를 domain에 넣지 않는다.

## 6. Configuration Rules

- [x] 환경 변수와 설정 파일을 추가하지 않는다.
- [x] runtime 설정 조회를 추가하지 않는다.
- [x] baseline은 숨겨진 global이 아니라 명시적 함수 인자로 받는다.
- [x] attachment count 정책은 후속 usecase policy로 남기고 domain 전이에 숨기지 않는다.
- [x] 테스트 fixture는 명시적 asset ID와 label을 사용한다.
- [x] 외부 서비스가 필요하지 않다.

## 7. Logging Requirements

### Product Log

- [x] 순수 domain 전이에 로그를 추가하지 않는다.
- [x] asset label이나 파일명을 기록하지 않는다.
- [x] 후속 usecase가 delta kind/count만 event로 변환할 수 있게 한다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] baseline 원문 dump를 금지한다.

### Development Log

- [x] 로그 대신 deterministic unit assertion으로 전이를 검증한다.
- [x] production console output을 추가하지 않는다.

## 8. State Machine Requirements

- [x] State는 `Known(references)`와 `LegacyUnknown`이다.
- [x] Event는 `Link(reference)`와 `Unlink(asset_id)`다.
- [x] Delta는 `Linked`, `Relabeled`, `Unlinked`, `Unchanged`다.
- [x] LegacyUnknown + no baseline은 명시적 failure다.
- [x] 성공 terminal 결과는 항상 `Known` snapshot이다.
- [x] 전이 함수는 외부 side effect를 수행하지 않는다.

## 9. TDD Plan

- [x] Known link/relabel/no-op RED 테스트를 먼저 작성한다.
- [x] Known unlink/missing/empty RED 테스트를 작성한다.
- [x] LegacyUnknown baseline required/preserve RED 테스트를 작성한다.
- [x] 정렬과 duplicate baseline 오류 테스트를 작성한다.
- [x] 최소 전이 구현으로 GREEN을 만든다.
- [x] domain/version 회귀를 실행한다.

## 10. Implementation Checklist

- [x] Domain test file을 먼저 작성하고 RED를 확인한다.
- [x] mutation/delta/outcome/error 타입을 정의한다.
- [x] baseline resolution을 구현한다.
- [x] link/relabel/unlink 전이를 구현한다.
- [x] 기존 `AttachmentSnapshotState::known` 검증을 재사용한다.
- [x] 공개 getter와 stable error code를 추가한다.
- [x] domain module export를 추가한다.
- [x] 관련 테스트와 formatting을 실행한다.

## 11. Validation Checklist

- [x] LegacyUnknown이 암묵적으로 empty가 되지 않는다.
- [x] Known empty와 LegacyUnknown이 계속 구분된다.
- [x] 동일 link와 없는 unlink는 no-op이다.
- [x] Relabel은 reference를 중복하지 않는다.
- [x] 다른 reference는 mutation 뒤에도 보존된다.
- [x] 결과 정렬이 입력 순서와 무관하다.
- [x] 외부 프레임워크/I/O 의존이 없다.
- [x] 로그와 환경 설정 변경이 없다.

## 12. Completion Report

- [x] 구현한 전이 계약을 기록한다.
- [x] RED/GREEN 테스트 결과를 기록한다.
- [x] LegacyUnknown 데이터 보존 evidence를 기록한다.
- [x] 결정적 정렬/no-op evidence를 기록한다.
- [x] 실행한 회귀/check를 기록한다.
- [x] 후속 commit/runtime 연결 범위를 기록한다.

### 완료 결과

- `AttachmentSnapshotMutation::{Link, Unlink}`와 `AttachmentSnapshotDelta::{Linked, Relabeled, Unlinked, Unchanged}`를 순수 domain 계약으로 추가했다.
- Known snapshot은 link, relabel, unlink 뒤 `AttachmentSnapshotState::known`을 다시 통과하므로 asset ID 정렬과 duplicate 방지가 한 validator에서 유지된다.
- 동일 label link와 존재하지 않는 unlink는 `Unchanged`이며, 마지막 unlink 결과는 `LegacyUnknown`이 아닌 `Known(empty)`다.
- `LegacyUnknown`은 명시적인 current association baseline 없이는 `LegacyBaselineRequired`로 실패한다. baseline이 있으면 전체 reference를 보존한 뒤 mutation을 적용해 Known으로 승격한다.
- RED는 module 부재로 확인했고 GREEN은 신규 domain 4개 테스트와 기존 attachment/version 회귀가 통과했다.
- `cargo fmt --all -- --check`와 `git diff --check`가 통과했다.
- 후속 태스크는 이 전이를 authoritative attachment revision commit에 연결하고, no-op/stale expected-current/idempotent retry를 usecase 수준에서 검증해야 한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 attachment mutation commit usecase를 최우선으로 평가한다.
- [x] Task 047 실제 결과를 기준으로 다음 기능 2~3개를 선택한다.
- [x] `AGENTS.md`와 충돌하지 않는지 확인한다.
- [x] 다음 번호 task를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Legacy attachment baseline을 안전하게 표현할 수 없다.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
