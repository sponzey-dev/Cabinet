# 작업 012: Bounded Inbox query contract
Status: Completed

## 목표와 범위
- [x] current document catalog와 document-linked capture metadata를 join하는 `ListInbox` 입력·출력·port 계약을 만든다.
- [x] newest-first cursor pagination, deleted/stale current exclusion과 bounded limit을 TDD로 정의한다. status filter는 local index task에서 physical index filter와 함께 추가한다.
- 제외: local filesystem index 구현, delete fan-out, backup/restore, desktop UI.

## 방법 선택
- 현재 순간: capture metadata는 document별 point read만 가능해 Inbox 목록을 현재 catalog와 bounded하게 join할 수 없다.
- 대상 언어·실행 단위: Rust domain/ports/usecases focused unit tests.
- 지배적 위험: whole document/history scan, title 또는 Markdown으로 status를 추론, stale/deleted metadata 노출.
- 선택한 방법론·패턴: current catalog authority와 document-linked metadata port를 분리하고, usecase가 opaque bounded cursor/page DTO만 조합한다.
- 검증 근거·종료 기준: filter/cursor/limit/current-only/metadata absence와 invalid input이 focused tests로 증명된다.

## 검증
- [x] RED: list contract/usecase가 없음을 실패 테스트로 확인한다.
- [x] GREEN: bounded current-only Inbox query와 fake port tests를 통과시킨다.
- [x] REFACTOR: existing current-document page naming과 error mapping을 재사용한다.
- [x] DOCS: ports/usecases source.md를 동기화한다.
- [x] REVIEW: no body/title/path/log output, history scan과 UI preference authority가 없다.

## 결과
- 변경: `CaptureInboxMetadataPageReader`와 `ListInboxUsecase`를 추가했다. index가 bounded newest-first candidate page를 제공하고 current pointer가 없는 stale/deleted candidate는 반환하지 않는다.
- 테스트: RED unresolved module 확인 후 `cargo test -p cabinet-usecases --test list_inbox_tests --locked --offline` -> PASS (3)
- 문서: ports/usecases source.md 동기화 완료.
- 위험/다음: status filter, durable metadata index/cursor, delete fan-out은 후속 task에서 구현한다.
