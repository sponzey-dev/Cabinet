# 작업 026: 검색 일치성과 local-10k 성능
Status: Completed

## 목표와 범위
- [x] 동일한 synthetic current corpus에서 desktop document search와 기존 REST search가 current document candidate를 일관되게 찾는지 확인한다.
- [x] release-mode selected FTS5 v2 search의 local-10k desktop p95 150ms 기준을 측정한다.
- [x] release-mode 기존 personal-local REST local-10k search/read p95 300ms 기준을 측정한다.
- [x] 측정 source/host/corpus/warm-up/sample/percentile를 기록하고 결과가 기준 미달이면 원인과 차단 조건을 남긴다.
- 제외: MCP, 신규 API, 검색 UX 재설계, package/RC 인증, 다른 컴퓨터 측정.

## 방법 선택
- 현재 순간: task024 검색 currentness/recovery, task025 REST security/lifecycle 계약을 검증했다. 성능 테스트는 release-only `#[ignore]` evidence suite로 분리되어 있다.
- 대상 언어·실행 단위: Tauri v2 selected-FTS5 integration benchmark와 cabinet-server 실제 loopback REST benchmark, plus a focused shared-corpus parity test if no existing one proves that contract.
- 지배적 위험: UI와 REST가 서로 다른 current candidate를 노출하거나, debug-mode·작은 fixture 결과를 10k release 성능으로 오인하는 것.
- 선택한 방법론·패턴: source and test setup을 확인하고 explicit release-mode ignored tests를 실행한다. Parity 공백이 확인되면 해당 test를 먼저 추가하고 source behavior는 관찰 후 필요한 최소 변경만 한다.
- 검증 근거·종료 기준: query p95 <=300ms, desktop local-10k p95 <=150ms, commit-to-search freshness p95 <=1s 목표를 corpus/host/source revision과 함께 평가한다. 목표와 증거가 다른 경우 성공 주장으로 대체하지 않는다.

## 검증
- [x] BASELINE: native desktop search command and REST worker both use the same selected durable FTS5 path; no same-profile candidate-parity test existed.
- [x] RED: added a focused same-profile desktop/actual-REST parity test before changing production behavior; current implementation passed on first execution.
- [x] GREEN: parity and all three release-mode performance measurements passed.
- [x] REFACTOR: no production behavior change was warranted.
- [x] DOCS: updated the native test source index to include parity and current-source freshness evidence.
- [x] REVIEW: exact release outputs, Apple M2 Max arm64/rustc 1.94.0 and synthetic-only profile recorded; whitespace check completed.

## 결과
- 변경: production code 변경 없음. Added one durable same-profile desktop/REST candidate-parity integration test and one release-only end-to-end current commit-to-search measurement; updated native test source index.
- 테스트: worker/lifecycle/parity suite 5/5. Apple M2 Max arm64, rustc 1.94.0: selected FTS5 desktop v2 search with 10,000 current docs + 5,000 asset metadata, 20 warm-ups/200 samples, p95 15.409ms (<=150ms); actual loopback REST over 10,000 current docs, 20 warm-ups/200 samples each, search p95 12.834ms and current-read p95 7.483ms (<=300ms); current-source durable authoring commit→projection→desktop-search readback on a one-document fixture, 20 warm-ups/200 samples, p95 116.095ms (<=1s). REST benchmark duration 156.50s. All synthetic only.
- 문서: source index updated. Phase 7 evidence is ready for synchronized update to plan/PROJECT/README/ROADMAP/SCHEDULE; no artifact receipt exists.
- 위험/다음: freshness p95 is an end-to-end single-document synthetic measurement, not a 10k mutation-under-load guarantee. Query/search p95 results are local measurements and not package or clean-machine certification. Next phase: Quick Capture and Inbox (REQ-12).
