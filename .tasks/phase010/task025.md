# 작업 025: Durable Inbox index
Status: Completed

## 목표와 범위
- [x] metadata create/update/delete와 함께 durable newest-first Inbox index를 원자 갱신한다.
- [x] missing/corrupt index recovery와 index-backed 10k query fixture를 focused tests로 증명한다.
- 제외: final p95 evidence, search freshness worker, package UI accessibility evidence.

## 방법 선택
- 현재 순간: local reader가 metadata directory를 whole scan하므로 10k p95 목표의 구조적 근거가 없다.
- 대상 언어·실행 단위: Rust local capture store index adapter.
- 지배적 위험: index와 metadata lifecycle의 불일치 또는 corrupt index를 stale data로 신뢰하는 것.
- 선택한 방법론·패턴: TDD, atomic durable index with fail-closed read/rebuild recovery.
- 검증 근거·종료 기준: create/update/delete/restart/recovery와 index-backed page test가 통과한다.

## 검증
- [x] RED: missing-index legacy page test failed before rebuild implementation.
- [x] GREEN: durable index lifecycle, restart, recovery, corruption and 10k page tests pass.
- [x] REFACTOR: metadata remains authority; index contains bounded query fields only.
- [x] DOCS: adapter source index updated.
- [x] REVIEW: no body/path in index; corrupt index fails closed and missing index rebuilds explicitly.

## 결과
- 변경: metadata mutation 전 index를 무효화하고, atomic index write·authority rebuild·index-backed page query를 추가했다.
- 테스트: `cargo test -p cabinet-adapters --test local_capture_note_store_tests --test inbox_index_contract_tests --locked` -> PASS (11)
- 문서: `crates/cabinet-adapters/src/source.md` 동기화 완료.
- 위험/다음: 200-sample/10k p95 evidence follows after index is durable.
