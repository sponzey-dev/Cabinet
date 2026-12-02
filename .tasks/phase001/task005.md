# Task 005. 동기 diff 한계 정책과 typed TooLarge 결과

## 1. Task Purpose

- [x] 큰 문서나 최악 입력을 무제한 동기 계산하지 않도록 불변 `DiffPolicy`를 도입한다.
- [x] `.tasks/plan.md` Phase 1의 sync byte/line/hunk limit과 `Complete`, `TooLarge`, `InvalidInput` 결과 목표에 기여한다.
- [x] 완료 후 compare와 restore preview는 같은 정책으로 입력을 제한하고 초과를 빈 diff가 아닌 안정적인 typed error로 반환해야 한다.

## 2. Current Context

- [x] task004에서 Myers sequence diff, hunk, old/new line number, count와 newline metadata를 구현했다.
- [x] task004 집중 테스트 12개, `cabinet-usecases` 전체 테스트, desktop authoring runtime 10개가 통과했다.
- [x] 현재 `DocumentLineDiffService::new(context_lines)`는 byte, line, hunk 제한 없이 모든 입력을 동기 계산한다.
- [x] 현재 compare/preview error에는 `TooLarge`가 없고 큰 입력과 정상 빈 diff를 구분할 수 없다.
- [x] background job/token은 아직 없으므로 이번 태스크는 안전한 거부 계약까지만 구현한다.

## 3. Scope

### Included

- [x] context, combined input bytes, combined lines, maximum returned hunks를 검증하는 immutable `DiffPolicy`를 정의한다.
- [x] pure service가 `Complete(DocumentDiffResult)` 또는 `TooLarge(DiffLimitReason)`를 반환하게 한다.
- [x] compare와 restore preview가 같은 policy를 명시적으로 주입받고 `document.diff_too_large` 계열 stable error를 반환하게 한다.

### Excluded

- [x] process-local background diff operation과 polling/cancel/expiry 상태머신은 후속 태스크로 넘긴다.
- [x] title summary와 attachment delta는 후속 태스크로 넘긴다.
- [x] Product/Field Debug 성능 logger와 p95 benchmark registry는 후속 성능 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `DiffPolicy`가 context lines, max combined bytes, max combined physical lines, max hunks를 생성 시 검증한다.
- [x] 입력은 네 개의 명시적 숫자이고 출력은 immutable policy 또는 `DiffPolicyError`다.
- [x] 0 limit과 context가 max lines보다 큰 구성이 `InvalidInput`으로 거부되면 성공이다.
- [x] 환경 변수, mutable global 또는 실행 중 policy 변경이 필요하면 실패다.

### Functional Unit 2

- [x] `DocumentLineDiffService`가 byte와 line을 Myers 실행 전에 검사하고 hunk 수를 결과 반환 전에 검사한다.
- [x] 입력은 두 본문과 주입된 policy이고 출력은 `Complete` 또는 reason이 `Bytes`, `Lines`, `Hunks`인 `TooLarge`다.
- [x] limit과 정확히 같은 입력은 계산하고 1 초과 입력은 해당 reason으로 즉시 거부하면 성공이다.
- [x] 초과 입력을 빈 hunk나 빈 lines의 성공 결과로 반환하면 실패다.

### Functional Unit 3

- [x] compare와 restore preview usecase가 동일한 policy service를 사용하고 typed limit 실패를 stable error로 mapping한다.
- [x] 입력은 repository/version port에서 읽은 snapshot이고 출력은 기존 complete DTO 또는 retry 가능한 `TooLarge` error다.
- [x] current-version, version-version, restore preview가 같은 초과 조건과 error code를 반환하면 성공이다.
- [x] history scan, raw body logging 또는 UI/framework type 의존이 추가되면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 usecase pure diff service, usecase error mapping과 테스트다.
- [x] domain entity, port와 infrastructure 구현은 변경하지 않는다.
- [x] repository/version I/O는 기존 usecase 경계에 남고 limit 계산은 snapshot 문자열만 받는다.
- [x] `DiffPolicy`와 `DiffComputation`은 외부 library 타입에 의존하지 않는다.
- [x] background 실행 포트나 adapter는 이번 태스크에서 만들지 않는다.
- [x] 설정 singleton, global mutable state, hidden I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] policy는 composition/usecase 생성 시 명시적으로 구성한다.
- [x] 외부 설정 파일과 환경 변수는 추가하지 않는다.
- [x] 기본 로컬 앱은 코드의 검증된 기본 policy로 별도 사용자 설정 없이 동작한다.
- [x] 생성 후 policy는 불변이며 함수/생성자 인자로만 전달한다.
- [x] 프로세스 중간 삽입, 변경, reload API를 만들지 않는다.
- [x] 테스트는 환경 변수가 아니라 `DiffPolicy` 객체를 직접 생성한다.

## 7. Logging Requirements

### Product Log

- [x] 이번 pure/usecase contract 태스크에는 logger 구현을 추가하지 않는다.
- [x] 본문, 제목, line, byte 원문을 기록하지 않는다.
- [x] 후속 logger가 사용할 stable reason만 typed enum/error code로 제공한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 초과 본문이나 diff operation을 dump하지 않는다.
- [x] 후속 진단은 line/byte count bucket과 reason만 허용한다.
- [x] 기존 비활성, scope, expiry 기준을 변경하지 않는다.

### Development Log

- [x] boundary test assertion으로 policy 동작을 검증한다.
- [x] production code에 `println` 또는 원문 dump를 추가하지 않는다.
- [x] 테스트 완료 후 남는 임시 로그를 만들지 않는다.

## 8. State Machine Requirements

- [x] 동기 계산은 `Complete`와 `TooLarge`의 typed result로 표현하고 상태머신은 만들지 않는다.
- [x] invalid policy는 생성 시 `InvalidInput` error로 종료한다.
- [x] `TooLarge`를 complete empty result로 변환하지 않는다.
- [x] boolean `is_too_large`와 nullable result 조합을 금지한다.
- [x] background query 상태는 이번 태스크에 포함하지 않는다.
- [x] 같은 policy와 입력은 같은 reason/result를 반환해야 한다.
- [x] typed 결과 분기와 usecase error mapping을 테스트한다.

## 9. TDD Plan

- [x] 0 limit과 context 초과 policy가 실패하는 테스트를 먼저 작성한다.
- [x] byte/line/hunk exact boundary와 1 초과 실패 테스트를 먼저 작성한다.
- [x] `TooLarge`가 empty complete와 구분되는 pattern matching 테스트를 작성한다.
- [x] compare current/version, version/version, restore preview의 동일 error code 테스트를 작성한다.
- [x] fake repository/version store로 외부 의존성을 대체하고 history 미조회를 확인한다.
- [x] 테스트마다 policy를 명시적으로 생성해 전달 방식도 검증한다.
- [x] logging code와 raw content 출력 부재를 source scan으로 검증한다.
- [x] background 상태머신이 추가되지 않음을 확인한다.
- [x] 실패 테스트 확인 후 preflight와 mapping 최소 구현을 작성한다.
- [x] 통과 후 duplicated policy/error mapping만 정리한다.

## 10. Implementation Checklist

- [x] policy와 limit result 실패 테스트를 먼저 작성한다.
- [x] 기존 무제한 service/API에서 테스트가 컴파일 또는 assertion 실패하는지 확인한다.
- [x] immutable `DiffPolicy`와 stable validation error를 구현한다.
- [x] byte/line preflight와 post-compute hunk limit를 구현한다.
- [x] compare/preview 생성자에 service/policy를 명시적으로 주입한다.
- [x] `TooLarge` usecase error code를 추가한다.
- [x] 환경/config/logging dependency를 추가하지 않는다.
- [x] nullable/boolean 상태 조합을 추가하지 않는다.
- [x] error mapping 중복을 정리한다.
- [x] focused, `cabinet-usecases` 전체, desktop authoring runtime 테스트를 실행한다.

## 11. Validation Checklist

- [x] invalid policy는 diff 실행 전에 거부된다.
- [x] byte/line limit은 Myers 실행 전 적용된다.
- [x] hunk limit 초과는 빈 성공 결과가 아닌 `TooLarge(Hunks)`다.
- [x] exact limit은 성공하고 1 초과 입력은 안정적으로 실패한다.
- [x] compare와 preview가 같은 policy와 stable error code를 사용한다.
- [x] current/history repository 조회 책임이 기존 경계를 벗어나지 않는다.
- [x] 외부 library 타입이 public policy/result 계약에 없다.
- [x] 환경 변수, global mutable 설정, raw body log가 없다.
- [x] 불필요한 상태머신/boolean flag가 없다.
- [x] 관련 테스트, targeted rustfmt, `git diff --check`가 통과한다.

## 12. Completion Report

- [x] 기본 `DiffPolicy`를 context 3, combined 2 MiB, combined 100,000 physical lines, 10,000 hunks로 고정했다. 계산은 `DiffComputation::Complete` 또는 `TooLarge(Bytes|Lines|Hunks)`를 반환한다.
- [x] `document_diff.rs`, `document.rs`, 세 usecase test를 변경했고 compare/preview에 `document.diff_too_large`와 retryable mapping을 추가했다.
- [x] 최초 테스트는 policy/result/error API 부재로 컴파일 실패했다. 구현 후 집중 테스트 17/17, usecase 전체 test executable 병렬 회귀와 doc-test가 exit 0으로 통과했다.
- [x] current/version compare와 restore preview는 동일 service policy를 주입받고 초과 시 같은 stable code를 반환하며 history list를 호출하지 않는다. desktop authoring runtime도 10/10 통과했다.
- [x] process-local background operation과 polling/cancel/expiry, title summary, slow-query bucket log와 p95 benchmark는 아직 남아 있다. desktop lib의 기존 graph rename fan-out 실패는 task004에서 분리 기록한 비관련 위험이다.
- [x] 다음 태스크는 기존 domain의 첫 물리 라인 제목 파생 규칙을 raw snapshot에도 재사용 가능하게 정리하고 title change summary를 diff 결과에 연결한다. source SHA-256은 `document_diff.rs=552665a1a80be22896f565f2d452147615824f0cdfa707bc3c720f2754cc1f0e`이다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인했으며 아직 미달성이다.
- [ ] 도달하면 추가 태스크를 생성하지 않는다.
- [x] task005 결과에서 title summary, background operation, 성능/log 검증이 남았음을 확인했다.
- [x] task006을 domain title derivation 재사용, typed title delta, compare/preview 동일성의 3개 기능으로 제한한다.
- [x] title-only, heading normalization, untitle fallback, compare/preview 테스트를 포함한다.
- [x] title 규칙을 domain에 한 번만 두고 usecase가 조합하는 방향이 AGENTS 원칙과 일치함을 확인했다.
- [x] 다음 파일명을 `task006.md`로 결정한다.
- [x] task005 완료 후 task006을 생성했다.
- [x] task006을 생성한 뒤 기존 domain title 파생 테스트와 diff output 계약을 확인하며 실행을 시작했다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] 제품 sync limit 기본값을 기존 문서에서 결정할 수 없고 안전한 보수값도 설정할 수 없으면 중지한다.
- [ ] Rust 테스트/포맷 환경을 실행할 수 없으면 중지한다.
- [ ] `TooLarge`를 빈 diff로 처리해야만 기존 계약을 유지할 수 있으면 중지하고 재설계한다.
- [ ] AGENTS의 설정/계층/로그 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한, 비밀값 또는 현재 범위 밖 플랫폼 결정이 필요하면 중지한다.
