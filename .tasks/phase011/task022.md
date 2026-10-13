# 작업 022: V2 Search Runtime Test Temporary-root Isolation
Status: Completed

## 목표와 범위
- [x] parallel desktop v2 search runtime tests가 distinct FTS5/document projection roots를 사용한다.
- [x] resource search→read→related runtime contract를 focused parallel run에서 통과시킨다.
- 제외: FTS5/search/runtime production implementation 변경, P3 listener work

## 방법 선택
- 현재 순간: `v2_knowledge_search_runtime_tests`의 sibling tests share PID/time-only root generation; full suite's related item count 0 is consistent with cross-test cleanup/race.
- 대상 언어·실행 단위: Rust desktop integration test fixture
- 지배적 위험: actual projection lag/failure를 fixture race로 오판하는 것
- 선택한 방법론·패턴: test-only PID/time/atomic sequence unique root; existing search/read/related assertions remain unchanged
- 검증 근거·종료 기준: focused test with parallel threads passes the resource read and related-item contract.

## 검증
- [x] RED: full workspace parallel v2 runtime failure captured
- [x] GREEN: atomic-sequenced temporary root and focused parallel test pass twice
- [x] REVIEW: production runtime behavior and ignored performance evidence stay unchanged

## 결과
- 변경: test-only v2 search `TempRoot`에 atomic sequence를 추가
- 테스트: `cargo test -p cabinet-desktop-shell --test v2_knowledge_search_runtime_tests --locked --offline -- --test-threads=2` -> PASS (2, ignored 1), twice
- 문서: Not required — production boundary unchanged
- 위험/다음: full workspace gate를 rerun해 remaining package failures를 확인한다.
