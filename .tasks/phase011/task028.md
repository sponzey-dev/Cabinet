# 작업 028: Phase 1 Recent Cursor and Concurrent-mutation Contract Audit
Status: Completed

## 목표와 범위
- [x] current recent-change cursor tamper/stale continuation evidence와 document/asset concurrent mutation evidence를 inventory한다.
- [x] plan acceptance gap이 있으면 one implementation-sized TDD task로 고정한다.
- 제외: listener, package, performance release evidence, unrelated projection refactor

## 방법 선택
- 현재 순간: v1 golden and v2 safe output seams are fixed; Phase 1 next explicit acceptance risks are cursor tampering/staleness and concurrent mutation freshness.
- 대상 언어·실행 단위: selected FTS5 recent-change adapter/platform contracts and desktop runtime tests
- 지배적 위험: cursor test가 only parser validation을 prove하거나 concurrent test가 stale payload exposure를 cover하지 않는 것
- 선택한 방법론·패턴: evidence-first contract audit, then one smallest failing scenario rather than broad feature work
- 검증 근거·종료 기준: each named P1 acceptance requirement has direct test evidence or an explicit isolated next task.

## 검증
- [x] REVIEW: tampered continuation maps to `IndexStale`; current port request validates basic cursor grammar/limit, but no direct oversized public adapter test exists
- [x] PLAN: task029 adds direct oversized cursor and snapshot mutation fail-closed adapter contract tests

## 결과
- 변경: 없음 — evidence audit only
- 확인: `fts5_knowledge_recent_changes_tests` directly covers a tampered valid cursor; it does not directly prove oversized cursor rejection or document/asset catalog mutation during the optimistic readback snapshot.
- 문서: no responsibility changed
- 위험/다음: task029 must exercise public adapter behavior, not only request constructors or internal helper methods.
