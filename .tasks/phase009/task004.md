# 작업 004: 후보 p95 scorecard와 hard gate
Status: Completed

## 목표와 범위

- [x] 동일 corpus fingerprint에서 FTS5와 Tantivy의 query·first/deep page·mutation p95 evidence를 protocol에 맞춰 수집한다.
- [x] 정확성·permission·delete/recovery·concurrent·package/memory·license/Rust compatibility를 결합한 typed scorecard hard gate를 만든다.
- 제외: engine 선택, production composition, public DTO와 durable projection 변경.

## 방법 선택

- 현재 순간: task003 입력에 더해 candidate runner가 one-prepared-index query p95와 commit-to-search mutation p95를 protocol sample count로 측정하고, scorecard가 fingerprint/SLO/hard gate를 fail-closed 한다. 아직 12개 scenario·두 corpus evidence set 조립과 scorecard run은 없다.
- 대상 언어·실행 단위: Rust `cabinet-core` evidence contract와 `cabinet-platform` feature-gated candidate benchmark/probe.
- 지배적 위험: 서로 다른 corpus·sample·consumer boundary 또는 raw engine order를 비교해 후보를 잘못 선택하는 것.
- 선택한 방법론·패턴: TDD, existing measurement protocol을 재사용하는 deterministic benchmark adapter와 pure typed gate evaluator.
- 검증 근거·종료 기준: required 12 scenarios, warm-up 20/query 200/mutation 100, local/shared latency boundary와 candidate identity/fingerprint가 누락되면 scorecard가 fail-closed하고, 완전한 evidence만 비교 가능한 aggregate result를 반환한다.

## 검증

- [x] RED: protocol, fingerprint 또는 hard-gate 누락 scorecard 거부와 query/mutation p95 collector 계약 테스트.
- [x] GREEN: deterministic fixture fingerprint, 12 scenario evidence set collector, release-only latency probe 및 typed scorecard/gate evaluator.
- [x] REFACTOR: shared duration percentile/sample helpers로 query와 commit-to-search measurement를 정리하고 focused regression 재실행.
- [x] DOCS: source index와 task/state evidence 동기화.
- [x] REVIEW: engine/public DTO leak, raw content/path output, full scan/offset comparison과 release scope drift가 없음을 확인.

## 결과

- 변경: `P1CandidateRunner`가 opaque fixture fingerprint에 묶인 12 scenario measured evidence set을 만들고 index build를 제외한 warm-up 20/query 200 p95와 delete→reinsert→commit→readback warm-up 20/mutation 100 p95를 측정한다. `P1CandidateScorecard`는 same-fingerprint measured SLO evidence와 eight hard gates를 fail-closed 평가하며 release-only probe가 aggregate p95를 기록한다.
- 테스트: focused query p95, mutation p95, scorecard tests PASS. release locked/offline p1 probe: local 10k FTS5 max search/commit p95 `0/0ms`, Tantivy `2/2ms`; shared 100k FTS5 `10/3ms`, Tantivy `11/142ms`; 모두 각 12 scenario, local `150ms`, shared `300ms`, freshness `1s` gate 통과.
- 문서: `crates/cabinet-platform/src/source.md` 동기화.
- 위험/다음: 두 후보가 hard gate를 통과했다. plan의 동률 규칙과 package/memory/build evidence로 engine을 결정하되 production composition은 다음 phase까지 변경하지 않는다.
