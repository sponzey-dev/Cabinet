# 작업 004: Complete Inbox Item usecase 경계
Status: Completed

## 목표와 범위
- [x] current metadata를 expected revision으로 처리 완료하는 repository port와 `CompleteInboxItem` usecase를 정의한다.
- [x] missing/stale/storage failure가 Markdown/history write 없이 typed result가 됨을 RED/GREEN으로 증명한다.
- 제외: durable adapter, list query, delete fan-out, capture document commit.

## 방법 선택
- 현재 순간: Inbox metadata의 pure expected-revision transition은 있으나 durable update/usecase가 없다.
- 대상 언어·실행 단위: Rust `cabinet-ports`, `cabinet-usecases`와 focused tests.
- 지배적 위험: UI가 status를 직접 저장하거나 completion이 document revision을 변경하는 것.
- 선택한 방법론·패턴: TDD, compare-and-replace metadata repository port와 explicit result DTO.
- 검증 근거·종료 기준: fake port test가 applied/replayed/stale/missing/unavailable result와 no document port dependency를 증명한다.

## 검증
- [x] RED: repository/usecase module 부재로 focused test import compile 실패를 확인했다.
- [x] GREEN: compare-and-replace port/usecase를 구현하고 3개 focused test를 통과했다.
- [x] REFACTOR: domain metadata transition을 재사용하고 storage row를 DTO에 노출하지 않는다.
- [x] DOCS: ports/usecases source.md를 책임과 contract에 동기화했다.
- [x] REVIEW: document body/history/path와 concrete adapter dependency가 없다.

## 결과
- 변경: Inbox metadata repository port, CompleteInboxItem usecase, focused test와 source indexes.
- 테스트: `cargo test -p cabinet-usecases --test complete_inbox_item_tests --locked --offline` -> PASS (3).
- 문서: ports/usecases source index 완료.
- 위험/다음: task005에서 pending Inbox metadata의 idempotent create/replay contract를 정의한다.
