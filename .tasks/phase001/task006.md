# Task 006. 첫 물리 라인 제목 delta를 diff 결과에 연결

## 1. Task Purpose

- [x] 문서 첫 번째 물리적 Markdown 라인의 변경을 본문 hunk와 별도의 typed title summary로 제공한다.
- [x] `.tasks/plan.md` Phase 1의 제목 변경 summary와 `DOC-001`, `DOC-008`, `DOC-009` 목표에 기여한다.
- [x] 완료 후 compare와 restore preview가 같은 domain title 파생 규칙으로 `Unchanged` 또는 `Changed(before, after)`를 반환해야 한다.

## 2. Current Context

- [x] task005에서 immutable `DiffPolicy`, byte/line/hunk limit와 typed `TooLarge`를 구현했다.
- [x] task005 집중 테스트 17개, usecase 전체 executable, doc-test, desktop authoring runtime 10개가 통과했다.
- [x] domain에는 `DocumentTitle::from_markdown_body`가 있고 heading marker 제거, 120자 제한, `제목 없는 문서` fallback을 한 곳에서 처리한다.
- [x] diff service는 raw snapshot 문자열만 받아 title summary를 만들 수 없고, usecase output에도 title delta가 없다.
- [x] title 규칙을 diff 모듈에 복제하면 editor/home/search와 향후 불일치하므로 domain API를 재사용해야 한다.

## 3. Scope

### Included

- [x] domain title 파생을 raw Markdown text에서도 호출할 수 있는 순수 API로 추출하고 기존 body API를 위임한다.
- [x] library-neutral `DocumentTitleDelta::Unchanged|Changed`를 `DocumentDiffResult`에 추가한다.
- [x] compare current/version, version/version, restore preview가 같은 title delta를 반환하는 계약 테스트를 추가한다.

### Excluded

- [x] 제목을 별도 저장 필드나 사용자 입력으로 추가하지 않는다.
- [x] attachment delta와 version snapshot schema는 Phase 2/3로 넘긴다.
- [x] background diff operation과 UI title section은 후속 Phase 1/5로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `DocumentTitle::from_markdown_text`가 기존 `from_markdown_body`와 동일한 첫 물리 라인 규칙을 제공하고 body API가 이를 위임한다.
- [x] 입력은 raw Markdown 문자열이고 출력은 유효하고 bounded된 `DocumentTitle`이다.
- [x] heading, plain text, 빈/구두점 제목, control, CRLF 입력이 기존 body API와 같으면 성공이다.
- [x] 별도 title parser가 usecase/UI에 생기거나 기존 title 결과가 변하면 실패다.

### Functional Unit 2

- [x] `DocumentDiffResult`가 `DocumentTitleDelta::Unchanged` 또는 이전/새 표시 제목을 가진 `Changed`를 제공한다.
- [x] 입력은 diff service의 두 snapshot 문자열이고 출력은 line hunk와 독립적인 typed title delta다.
- [x] 첫 줄 표시 제목이 같으면 Unchanged, 다르면 Changed이며 내부 ID/path가 포함되지 않으면 성공이다.
- [x] title-only 변경이 line diff에는 있으나 summary가 Unchanged이거나 별도 metadata 제목을 사용하면 실패다.

### Functional Unit 3

- [x] compare와 restore preview output이 같은 title delta accessor를 노출한다.
- [x] 입력은 기존 current/version snapshot이고 출력은 동일한 title delta다.
- [x] current-version, version-version, restore preview의 같은 본문 쌍 결과가 같으면 성공이다.
- [x] history scan, repository write, 별도 title field 조회가 추가되면 실패다.

## 5. Architecture Notes

- [x] domain은 title 파생 규칙과 `DocumentTitle`만 책임진다.
- [x] usecase pure diff service는 domain API를 호출해 결과 DTO를 조합한다.
- [x] repository/version I/O는 기존 usecase에 남고 domain/diff service에는 외부 I/O가 없다.
- [x] `DocumentTitleDelta`는 usecase 제품 계약이며 `similar` 또는 UI 타입에 의존하지 않는다.
- [x] adapter와 infrastructure는 이번 태스크에서 변경하지 않는다.
- [x] global state, hidden I/O, 환경 조회를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] title 최대 길이와 fallback은 기존 domain 상수를 그대로 사용한다.
- [x] diff policy는 task005의 불변 객체를 유지한다.
- [x] runtime 중간 title 규칙 변경이나 동적 locale 설정을 만들지 않는다.
- [x] dependency injection이 필요한 새 외부 구성은 없다.
- [x] 기본 로컬 앱은 수동 설정 없이 동일 제목을 파생해야 한다.

## 7. Logging Requirements

### Product Log

- [x] title/diff 정상 계산 로그를 추가하지 않는다.
- [x] 이전/새 제목 원문을 Product Log에 기록하지 않는다.
- [x] typed title delta는 presentation DTO 용도로만 사용한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] title 원문, 첫 줄, diff body를 기록하지 않는다.
- [x] 기존 scope/expiry/masking 정책을 변경하지 않는다.
- [x] 후속 진단에서도 title 변경 여부만 boolean/count로 다룬다.

### Development Log

- [x] domain/usecase assertion으로 title derivation을 검증한다.
- [x] runtime `println`과 raw title dump를 추가하지 않는다.
- [x] production 기본 동작에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] title delta는 두 입력의 순수 비교이므로 상태머신이 필요하지 않다.
- [x] `Unchanged`와 `Changed`를 enum으로 표현하고 boolean+nullable title 조합을 사용하지 않는다.
- [x] background job 상태는 이번 태스크에서 변경하지 않는다.
- [x] title 파생 실패 상태를 만들지 않고 domain fallback 규칙을 적용한다.
- [x] 같은 입력에 같은 delta를 반환해야 한다.
- [x] restore 상태머신에는 side effect를 추가하지 않는다.
- [x] enum branch를 unit test로 검증한다.

## 9. TDD Plan

- [x] raw text title API와 기존 body API 결과 동일성 실패 테스트를 먼저 작성한다.
- [x] title-only Changed, 동일 표시 제목 Unchanged, heading/fallback/CRLF 테스트를 먼저 작성한다.
- [x] compare와 restore preview title delta 동일성 테스트를 작성한다.
- [x] title 변경이 line hunk count와 독립적으로 제공되는지 테스트한다.
- [x] fake repository/version store를 유지하고 history/write가 없음을 검증한다.
- [x] 외부 설정이 없음을 source scan으로 확인한다.
- [x] raw title/body logging이 없음을 source scan으로 확인한다.
- [x] 상태머신이 불필요함을 enum 구조로 검증한다.
- [x] 실패 테스트 확인 후 domain 위임과 DTO 최소 구현을 작성한다.
- [x] 통과 후 title 변환 중복을 제거한다.

## 10. Implementation Checklist

- [x] domain title derivation과 usecase delta 테스트를 먼저 작성한다.
- [x] 새 API/delta accessor 부재로 실패하는지 확인한다.
- [x] raw text domain API를 추가하고 body API를 위임한다.
- [x] typed `DocumentTitleDelta`와 accessor를 구현한다.
- [x] compare/preview output에서 같은 delta를 노출한다.
- [x] adapter/infrastructure/환경 설정을 변경하지 않는다.
- [x] title/body 원문 로그를 추가하지 않는다.
- [x] boolean/nullable 상태 조합을 추가하지 않는다.
- [x] 중복 title parsing을 정리한다.
- [x] focused domain/usecase, 전체 domain/usecase, desktop authoring runtime 테스트를 실행한다.

## 11. Validation Checklist

- [x] raw text와 DocumentBody 제목 파생 결과가 동일하다.
- [x] heading marker, CRLF, empty/punctuation fallback, 120자 제한이 유지된다.
- [x] title-only 변경은 `Changed`이고 동일 표시 제목은 `Unchanged`다.
- [x] title delta가 body hunk와 별도 accessor로 제공된다.
- [x] compare와 restore preview가 같은 delta를 반환한다.
- [x] history scan, repository write, 별도 title metadata 조회가 없다.
- [x] 외부 library/UI 타입이 title delta에 없다.
- [x] 환경/global mutable 설정과 raw title log가 없다.
- [x] 불필요한 상태머신이나 boolean flag가 없다.
- [x] 관련 테스트, targeted rustfmt, `git diff --check`가 통과한다.

## 12. Completion Report

- [x] `DocumentTitle::from_markdown_text`를 추가하고 기존 `from_markdown_body`가 같은 순수 규칙에 위임하도록 정리했다.
- [x] `DocumentTitleDelta::Unchanged|Changed { before, after }`를 `DocumentDiffResult`에 포함하고 compare/preview 출력 accessor를 연결했다.
- [x] 변경 파일은 `cabinet-domain/src/document.rs`, domain metadata 테스트, `cabinet-usecases/src/document.rs`, `document_diff.rs`, compare/preview 테스트다.
- [x] API와 accessor 부재로 실패하는 테스트를 먼저 확인한 뒤 최소 구현으로 focused domain 6개와 usecase 18개를 통과시켰다.
- [x] 전체 domain/usecase 테스트 executable은 병렬 32개 실행으로 모두 통과했고 doc-test도 통과했다. 기본 직렬 실행은 모든 assertion 통과 후 프로세스 종료가 장시간 지연되는 기존 test harness 특성이 있어 중단했다.
- [x] desktop authoring runtime 테스트 10개, targeted rustfmt, `git diff --check`를 통과시켰다.
- [x] compare와 restore preview가 동일한 title delta를 반환하고 repository write/history scan/별도 title metadata 조회를 추가하지 않았음을 검증했다.
- [x] background diff operation, attachment delta, UI title section은 남아 있으며 다음 태스크는 Phase 1의 background operation 상태 계약을 다룬다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 아직 미달성임을 확인했다.
- [x] Phase 1의 background diff operation과 이후 Phase 2~8 목표가 남아 있으므로 루프를 계속한다.
- [x] task006 실제 결과에서 가장 우선인 Phase 1 background operation 상태 계약을 선택했다.
- [x] 다음 태스크를 상태 전이, 시작/조회/취소 계약의 기능 3개로 제한했다.
- [x] 상태 전이 실패 테스트와 usecase 계약 검증을 포함한다.
- [x] `AGENTS.md` 계층/설정/로그/상태 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task007.md`로 결정했다.
- [x] task006 완료 후 task007을 생성한다.
- [x] task007 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] 기존 domain title 규칙과 PROJECT 목표가 충돌하면 중지한다.
- [ ] domain/usecase 테스트 환경을 실행할 수 없으면 중지한다.
- [ ] title을 별도 mutable metadata로 저장해야만 구현 가능하면 중지하고 재설계한다.
- [ ] AGENTS의 계층/설정/로그 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한, 비밀값 또는 현재 범위 밖 플랫폼 결정이 필요하면 중지한다.

