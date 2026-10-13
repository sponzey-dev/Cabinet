# 작업 013: current 검색·기존 REST read/search freshness
Status: In Progress

## 목표와 범위
- [ ] document/asset current-only indexed search는 bounded pagination/ranking을 사용하고 deleted/stale documents/assets를 재노출하지 않는다.
- [ ] canonical create/edit/delete/restore/asset changes update or repair existing search projections idempotently and reflect durable current source.
- [ ] 기존 opt-in loopback REST read/search는 same current-authority, safe output, bounded limits/cursors, permission/audit/rate failure semantics를 유지한다; API surface 확장 금지.
- [ ] 검색/조회 p95 300ms 및 기존 UI 150ms / freshness 1초 목표를 current-source benchmark/evidence로 검증하거나 측정 조건과 차이를 기록한다.
- 제외: 신규 REST/MCP/write API, remote/server mode, semantic/AI search, 조직 권한 UI, clean-machine/user GUI 인증.

## 방법 선택
- 현재 순간: Phase 5 task012에서 Canvas/document/asset identity와 current mutation boundaries를 재검증했다. 검색은 FTS index, selected-search projection generation/recovery, desktop v2 runtime와 opt-in REST read path로 분산돼 있다.
- 대상 언어·실행 단위: search usecases, projection writer/recovery adapters, FTS5 runtime/query mapper, local REST transport/listener opt-in boundaries and synthetic 10k fixtures.
- 지배적 위험: stale/deleted content가 검색에 남거나 current source 대신 history 전체 scan이 발생할 수 있고, local REST/UI의 pagination·scope·audit contracts가 다르게 동작할 수 있다.
- 선택한 방법론·패턴: source index와 existing performance/runtime tests를 먼저 매핑한다. current freshness/no-leak/authorization gaps를 tests-first 재현하고 query/index boundaries만 최소 수정한다; no API expansion.
- 검증 근거·종료 기준: current create/edit/delete/restore/asset projection reconciliation, stale/corrupt recovery, UI/REST read parity, fail-closed permission/audit, bounded pagination and current-source performance targets pass or are accurately classified.

## 검증
- [ ] RED/BASELINE: canonical mutation→search projection→UI/native/REST read paths, index generation and permission/audit/freshness counters are mapped.
- [ ] GREEN: confirmed gaps get focused tests first; preserve selected FTS5 and current-only contracts.
- [ ] REFACTOR: no full body/history scan or new remote dependencies; keep listener opt-in.
- [ ] DOCS: update `PROJECT.md` REQ-11/21, search/REST source indexes, README/ROADMAP/SCHEDULE and evidence ownership.
- [ ] REVIEW: targeted Rust/desktop/REST/performance tests, 10k fixture measures, stale/corrupt repair, `git diff --check`.

## 결과
- 변경: Pending
- 테스트: Not run
- 문서: Pending
- 위험/다음: Pending; do not represent local REST/MCP as remote/shared support.
