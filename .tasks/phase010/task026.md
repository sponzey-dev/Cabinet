# 작업 026: Capture·Inbox 성능 증거
Status: Completed

## 목표와 범위
- [x] deterministic 10k Inbox fixture에서 200회 page query의 p95를 측정하고 300ms 목표를 검증한다.
- [x] capture durable success의 200회 측정 protocol과 300ms p95 evidence를 기존 performance 계약에 연결한다.
- 제외: search freshness worker, package·accessibility final evidence.

## 방법 선택
- 현재 순간: durable Inbox index와 10k index-backed page fixture는 있으나 release-ready latency sample/evidence가 없다.
- 대상 언어·실행 단위: Rust adapter/usecase performance evidence tests.
- 지배적 위험: fixture setup 또는 unindexed scan을 query latency로 잘못 측정하거나 fingerprint 없는 결과를 release evidence로 주장하는 것.
- 선택한 방법론·패턴: TDD, deterministic fixture and measured p95 protocol.
- 검증 근거·종료 기준: warm-up·200 samples·fixture fingerprint·p95 assertion이 capture와 Inbox query에서 통과한다.

## 검증
- [x] RED: Inbox target가 없을 때 performance report test가 compile failure로 거부됐다.
- [x] GREEN: 10k Inbox query와 capture measurement가 accepted bounded evidence를 낸다.
- [x] REFACTOR: 10k fixture setup, warm-up 20회와 measured query 200회 boundary를 명시했다.
- [x] DOCS: core source index와 task/state synchronization.
- [x] REVIEW: measured query는 durable index만 사용하며 evidence에 body/path/ID를 기록하지 않는다.

## 결과
- 변경: `InboxPageLookup`·`CaptureDurableSuccess` target과 10k Inbox/canonical capture 200-sample p95 test를 추가했다.
- 테스트: `cargo test -p cabinet-core --test performance_tests --locked` -> PASS (13); `cargo test -p cabinet-adapters --test local_capture_note_store_tests --test inbox_index_contract_tests --locked` -> PASS (12); `cargo test -p cabinet-desktop-shell --test quick_capture_runtime_tests --locked durable_quick_capture_success_p95_is_within_three_hundred_milliseconds` -> PASS (1, 34.05s)
- 문서: `crates/cabinet-core/src/source.md` 동기화 완료.
- 위험/다음: capture UI draft recovery, Cmd+Enter와 saved/open-document affordance가 남아 있다.
