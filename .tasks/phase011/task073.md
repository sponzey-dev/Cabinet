# 작업 073: MCP Local-10k Read Performance Evidence
Status: Completed

## 목표와 범위
- [x] current personal-local MCP read/query path의 local-10k, 20 warm-up/200 samples를 재현하는 focused benchmark fixture를 만든다.
- [x] current personal-local MCP read/query path의 p95 300ms evidence를 수집한다.
- [x] benchmark는 canonical current projection/query path를 사용하고 body/history 전체 scan을 측정 대상으로 숨기지 않는다.
- 제외: unsigned package client smoke, desktop sidecar delivery, REST listener, remote MCP transport.

## 방법 선택
- 현재 순간: 10k fixture는 actual personal-local port, configured access guard, durable audit와 six read/query routes를 실행한다. 그러나 audit append가 매 fact마다 전체 directory를 scan해 1,320 sample run의 p95 evidence를 왜곡한다.
- 대상 언어·실행 단위: platform/server benchmark fixture and stable aggregate report.
- 지배적 위험: audit append의 O(n) fact-directory scan이 measured read/query latency를 악화시킨다.
- 선택한 방법론·패턴: fixed corpus builder, explicit warm-up/sample counts, configured guard and durable audit; audit sequencing repair is a separate Tidy First task.
- 검증 근거·종료 기준: audit append가 bounded sequencing으로 분리된 뒤 focused benchmark가 content/path 없이 aggregate p95를 출력하고 각 route가 300ms 이내임을 확인한다.

## 검증
- [x] RED: no local-10k MCP performance evidence; original fixture also lacked the recent-change projection port trait.
- [x] GREEN: task075 focused p95 test/report passes after task074 audit sequencing repair.
- [x] REFACTOR: corpus setup is outside timed loops; six routes include four tools plus document/asset `resources/read` through configured guard.
- [x] DOCS: task075 records final p95 measurement conditions and aggregate values.
- [x] REVIEW: compile-only evidence confirms fixture construction; every response must be a result and emitted aggregate excludes corpus/path/internal identifiers.

## 결과
- 변경: `mcp_local_10k_performance_tests.rs` fixture; it uses a larger test-only rate bucket while retaining production rate/audit adapters to avoid measuring deliberate 120/min rejection.
- 테스트: `cargo test -p cabinet-server --test mcp_local_10k_performance_tests --locked --offline --no-run` -> PASS; full 1,320-request measurement stopped after durable audit directory-scan scaling was identified.
- 문서: task record is the closest measurement evidence; no production contract changed.
- 위험/다음: task074 removed per-append full-directory scan and task075 supplied p95 evidence. task070 delivery and package smoke remain independently blocked by stdio ownership decision.
