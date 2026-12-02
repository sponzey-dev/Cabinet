# 작업 002: Capture journal claim port 계약
Status: Completed

## 목표와 범위
- [x] capture operation facts의 durable claim/replay port 계약을 정의한다.
- [x] port fake를 이용해 claim/replay와 conflict/unavailable 실패 경로를 RED/GREEN으로 증명한다.
- 제외: Inbox metadata persistence, document commit orchestration, Inbox UI.

## 방법 선택
- 현재 순간: domain lifecycle은 있으나 CaptureNote journal port와 claim usecase가 없다.
- 대상 언어·실행 단위: Rust `cabinet-ports`, `cabinet-usecases`와 unit/integration tests.
- 지배적 위험: immutable facts가 retry에서 바뀌거나 concrete local storage가 usecase에 주입되는 것.
- 선택한 방법론·패턴: TDD, consumer-owned port DTO와 fake repository contract.
- 검증 근거·종료 기준: focused port/usecase tests가 claim idempotency와 typed storage failure를 증명한다.

## 검증
- [x] RED: journal/usecase module 부재로 focused test import compile 실패를 확인했다.
- [x] GREEN: port types와 claim usecase를 구현하고 4개 집중 테스트를 통과했다.
- [x] REFACTOR: existing `DocumentOperationId`, `DocumentId`, `WorkspaceId`를 재사용했다.
- [x] DOCS: ports/usecases source.md를 public contract와 동기화했다.
- [x] REVIEW: usecase는 port만 소비하고 body·storage path를 받거나 기록하지 않는다.

## 결과
- 변경: capture journal port, claim usecase, focused test와 source indexes.
- 테스트: `cargo test -p cabinet-usecases --test claim_capture_note_tests --locked --offline` -> PASS (4).
- 문서: ports/usecases source index 완료.
- 위험/다음: task003에서 Inbox metadata status/revision 및 repository contract를 정의한다.
