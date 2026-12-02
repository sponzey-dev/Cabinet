# Task 004. 순서 기반 line diff와 hunk 좌표 계약

## 1. Task Purpose

- [x] 같은 줄 번호끼리 비교하는 positional `line_diff`를 결정적인 sequence diff로 교체한다.
- [x] `.tasks/plan.md` Phase 1과 `DOC-008`, `DOC-009`, `DOC-010`의 순서 기반 본문 diff 목표에 기여한다.
- [x] 완료 후 한 줄 삽입/삭제가 뒤의 동일 줄을 변경으로 오인하지 않고, compare와 restore preview가 hunk 및 이전/새 줄 번호가 있는 동일 결과를 반환해야 한다.

## 2. Current Context

- [x] task003에서 shared shell semantic token과 최소 글자 크기를 정리했고 집중 테스트 15개, desktop 전체 테스트 266개, asset bundle build를 통과했다.
- [x] `CompareDocumentVersionsUsecase`와 `PreviewDocumentRestoreUsecase`는 `crates/cabinet-usecases/src/document.rs`의 비공개 `line_diff`를 공유한다.
- [x] 현재 `line_diff`는 양쪽 같은 index를 비교해 중간 삽입 후 뒤의 모든 줄을 Removed/Added 쌍으로 만든다.
- [x] 현재 `LineDiff`에는 kind와 text만 있고 hunk, old/new line number, added/removed count가 없다.
- [x] 검증된 Myers 구현으로 `similar` 3.1.1을 고정하되 public 계약에는 crate 타입을 노출하지 않는다.

## 3. Scope

### Included

- [x] pure `DocumentLineDiffService`가 Myers sequence operation을 내부 제품 `LineDiff`로 변환한다.
- [x] context로 묶인 `DiffHunk`와 old/new line number, added/removed count를 제품 DTO로 제공한다.
- [x] 삽입, 삭제, 연속 변경, 문서 시작/끝, 빈 문서, 동일 문서, CRLF/LF, 한글과 trailing newline 경계를 테스트한다.

### Excluded

- [x] `DiffPolicy`의 byte/line/hunk sync limit과 `TooLarge` background operation은 후속 태스크로 넘긴다.
- [x] 제목 변경 summary와 첨부 관계 diff는 후속 Phase 1/3 태스크로 넘긴다.
- [x] desktop command, transport, React diff workspace는 Phase 3/5 전까지 연결하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `DocumentLineDiffService::compare(left, right)`가 Myers line sequence 결과를 제품 operation으로 변환한다.
- [x] 입력은 두 Markdown 본문 문자열이고 출력은 라이브러리 타입을 포함하지 않는 불변 diff result다.
- [x] 중간 삽입/삭제 뒤 동일한 줄이 `Equal` context로 유지되고 결과 순서가 매 실행마다 같으면 성공이다.
- [x] 같은 index 비교, line 내용 손실, library enum의 public 노출이 발생하면 실패다.

### Functional Unit 2

- [x] 연속된 change와 인접 context를 `DiffHunk`로 그룹화하고 각 line에 1-based old/new line number를 부여한다.
- [x] 입력은 sequence operation과 고정 context size이며 출력은 hunk start 좌표, line 목록, added/removed count다.
- [x] Equal은 양쪽 번호, Added는 new 번호만, Removed는 old 번호만 가지며 hunk count 합계가 result summary와 같으면 성공이다.
- [x] 0-based 번호 노출, added/removed count 불일치, 서로 떨어진 변경이 잘못 합쳐지면 실패다.

### Functional Unit 3

- [x] current-version compare와 restore preview가 동일한 diff service 및 hunk DTO를 사용하게 한다.
- [x] 입력은 기존 repository/version port에서 읽은 문자열 snapshot이고 출력은 동일한 `DiffResult`다.
- [x] 동일 본문 쌍에 대해 두 유스케이스의 hunk/line/count가 완전히 같으면 성공이다.
- [x] 유스케이스가 별도 diff 알고리즘을 구현하거나 history 전체를 조회하면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 usecase 내부 pure service, usecase DTO와 해당 unit/contract test다.
- [x] domain entity와 repository/version port 계약은 변경하지 않는다.
- [x] 유스케이스는 외부 port에서 snapshot을 읽은 뒤 pure diff service에 문자열만 전달한다.
- [x] 파일시스템, DB, network, clock, environment 접근을 diff service에 추가하지 않는다.
- [x] `similar`는 private implementation dependency이며 `DiffResult`, `DiffHunk`, `LineDiff`만 public 제품 계약으로 노출한다.
- [x] global state, singleton, 숨겨진 I/O와 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] 이번 태스크의 context size는 service 생성자에 명시적으로 전달하거나 검증된 기본 생성자를 사용한다.
- [x] diff 실행 중 환경 값을 읽거나 변경하지 않는다.
- [x] context 기준은 불변 value로 취급하고 유스케이스에 명시적으로 주입한다.
- [x] runtime 재설정 API와 global config를 만들지 않는다.
- [x] sync limit 정책은 구현하지 않고 후속 태스크에서 별도 `DiffPolicy`로 도입한다.

## 7. Logging Requirements

### Product Log

- [x] 정상 pure diff마다 Product Log를 추가하지 않는다.
- [x] 본문, 제목, diff line 원문을 기록하지 않는다.
- [x] 이 태스크는 운영 상태 변화가 없으므로 Product Log event를 만들지 않는다.

### Field Debug Log

- [x] pure algorithm 태스크에는 Field Debug Log가 필요하지 않다고 결정한다.
- [x] line 원문과 diff operation dump를 기록하지 않는다.
- [x] 기존 활성화 범위, 만료, masking 정책을 변경하지 않는다.
- [x] 후속 성능 태스크에서 count bucket만 허용한다.

### Development Log

- [x] 테스트 assertion으로 sequence와 좌표를 검증하고 runtime 개발 로그를 추가하지 않는다.
- [x] 알고리즘 내부 line 원문 dump를 만들지 않는다.
- [x] production bundle 기본 동작에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] pure 동기 계산은 side effect, retry, cancellation이 없으므로 상태머신이 필요하지 않다고 결정한다.
- [x] 결과는 `Complete`에 해당하는 immutable `DiffResult`로 반환한다.
- [x] background `Accepted/Running/Completed/Cancelled/Expired/Failed` 상태는 이번 태스크에서 구현하지 않는다.
- [x] boolean flag 조합으로 algorithm 상태를 표현하지 않는다.
- [x] hunk grouping은 pure deterministic function으로 유지한다.
- [x] 실패 상태는 dependency panic이 아니라 입력 정책 도입 태스크에서 typed result로 확장한다.
- [x] 같은 입력이 같은 결과를 내는 결정성 테스트를 작성한다.

## 9. TDD Plan

- [x] 한 줄 중간 삽입이 뒤의 동일 줄을 Added/Removed로 오인하지 않는 실패 테스트를 먼저 작성한다.
- [x] 한 줄 삭제, 연속 교체, 시작/끝 변경의 hunk 및 1-based 좌표 실패 테스트를 작성한다.
- [x] 빈 문서, 동일 문서, CRLF/LF, 한글, trailing newline 경계 테스트를 작성한다.
- [x] current-version compare와 restore preview의 결과 동일성 테스트를 작성한다.
- [x] fake document repository와 fake version store로 외부 의존성을 대체한다.
- [x] context size가 생성자에서 명시적으로 전달되는 테스트를 작성한다.
- [x] 로그가 추가되지 않고 원문을 기록하지 않는 source review를 수행한다.
- [x] 이 태스크에는 상태 전이가 없음을 검증한다.
- [x] 실패 테스트를 확인한 뒤 `similar` Myers를 감싼 최소 구현을 작성한다.
- [x] 통과 후 DTO naming과 grouping 중복만 정리한다.

## 10. Implementation Checklist

- [x] pure diff service와 usecase contract 테스트를 먼저 작성한다.
- [x] 기존 positional 구현에서 insertion/hunk/coordinate 테스트가 실패하는지 확인한다.
- [x] `similar` 3.1.1 dependency를 정확한 버전으로 고정한다.
- [x] library operation을 내부 `LineDiff`와 `DiffHunk`로 mapping한다.
- [x] compare와 preview가 한 service instance를 사용하도록 조립한다.
- [x] repository/version port 외 외부 의존성이 없음을 확인한다.
- [x] 설정과 로그를 추가하지 않는다.
- [x] 순수 계산에 상태 flag를 추가하지 않는다.
- [x] DTO accessor와 grouping 책임의 중복을 정리한다.
- [x] focused usecase tests와 `cabinet-usecases` 전체 테스트를 실행한다.

## 11. Validation Checklist

- [x] 한 줄 삽입 뒤 동일 줄이 context로 유지된다.
- [x] 삭제, 연속 변경, 시작/끝 변경의 operation 순서와 hunk 좌표가 정확하다.
- [x] Equal/Added/Removed line number와 added/removed count가 일치한다.
- [x] 동일, 빈, CRLF/LF, 한글과 trailing newline 입력 결과가 명시된 규칙을 따른다.
- [x] current-version compare와 restore preview가 같은 result 계약을 반환한다.
- [x] usecase가 current/version snapshot만 읽고 history list를 호출하지 않는다.
- [x] public DTO가 `similar` crate 타입에 의존하지 않는다.
- [x] 환경 변수, global mutable 설정, 로그 원문 노출이 없다.
- [x] pure 계산에 불필요한 상태머신이나 boolean flag가 없다.
- [x] focused 및 `cabinet-usecases` 전체 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] positional `line_diff`를 `DocumentLineDiffService`로 교체하고 Myers sequence operation을 library-neutral `DocumentDiffResult`, `DiffHunk`, `LineDiff`로 변환했다. Equal/Added/Removed에 1-based old/new 좌표와 hunk/전체 count를 추가했다.
- [x] `crates/cabinet-usecases/src/document_diff.rs`, `document.rs`, `lib.rs`, 비교/복원 테스트를 변경했고 `similar = =3.1.1`과 Cargo.lock checksum을 고정했다.
- [x] 최초 insertion 테스트는 뒤의 두 동일 줄까지 Removed/Added로 오인해 실패했다. 최소 구현 후 집중 테스트 12/12와 `cabinet-usecases` 전체 테스트가 exit 0으로 통과했다.
- [x] current-version과 version-version의 동일 본문 쌍 결과가 완전히 같고 history list 호출이 0임을 검증했다. restore preview도 같은 service 결과를 반환하며 desktop authoring runtime 10/10이 통과했다.
- [x] sync byte/line/hunk limit, typed `TooLarge`, 제목 변경 summary, background operation은 아직 없다. desktop lib 전체에서는 diff와 무관하고 변경 전 파일에 존재하는 graph rename fan-out 테스트 1건이 expected 6/actual 4로 실패했다.
- [x] 후속 태스크는 immutable `DiffPolicy`, preflight limit, `Complete/TooLarge/InvalidInput` 결과를 구현한 뒤 background operation 계약으로 이어간다. source SHA-256은 `document_diff.rs=daa2b0a439c20c6398d017929ead3681c4fd235d767dc42e2db0b0a6d8784999`이다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표 도달 여부를 확인했으며 아직 미달성이다.
- [ ] 도달하면 추가 태스크를 생성하지 않는다.
- [x] task004 결과에서 sync limit, title summary, background query가 남았음을 확인했다.
- [x] CPU/메모리 안전을 위해 DiffPolicy 검증, preflight limit, typed result를 다음 우선 기능으로 선택했다.
- [x] task005에 invalid policy, byte/line/hunk 경계, TooLarge 회귀 테스트를 포함한다.
- [x] 명시적 설정 주입과 typed result가 `AGENTS.md` 원칙과 일치함을 확인했다.
- [x] 다음 태스크 파일명을 `task005.md`로 결정한다.
- [x] task004 완료 결과를 기록한 뒤 task005를 생성했다.
- [x] task005를 생성한 뒤 기존 service와 usecase error 계약을 확인하며 실행을 시작했다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] line ending 또는 trailing newline의 제품 의미를 기존 코드와 테스트에서 결정할 수 없으면 중지한다.
- [ ] dependency를 설치하거나 Rust test를 실행할 수 없으면 중지한다.
- [ ] public DTO가 외부 library 타입에 의존해야만 구현 가능하면 중지하고 재설계한다.
- [ ] AGENTS의 계층/설정/로그 원칙과 충돌하면 중지한다.
- [ ] 기존 사용자 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한, 비밀값 또는 현재 범위 밖 플랫폼 결정이 필요하면 중지한다.
