# 작업 009: Graph current-authority와 안전한 조회
Status: Completed

## 목표와 범위
- [x] Global Graph document node authority는 current document catalog, relation edge authority는 current Graph projection이며 stale projection/version pointer alone으로 삭제 문서를 되살리지 않는다.
- [x] Local/Global query에서 deleted/stale/unresolved/orphan/existing-only 필터는 같은 snapshot과 backend authority를 사용하고 제거된 node의 edge도 제거한다.
- [x] restart 뒤 current catalog·relation projection·Graph query 결과가 일치하고 내부 path/ID가 일반 표시 문자열에 섞이지 않는다.
- 포함: REQ-09 current catalog/relation authority, Local/Global query/filter parity, bounded query/readback and restart.
- 제외: tag parser/safe-query/presentation preference 상세(후속 Task), topology layout 변경, Canvas, Graph 재설계, 실제 사용자 자료, package/RC·사람 GUI 인증.

## 방법 선택
- 현재 순간: Phase 4 completed; Phase 5 begins. Owning indexes identify `authoritative_global_graph.rs`, `global_graph.rs`, graph adapters and native/desktop graph test groups.
- 대상 언어·실행 단위: Rust domain/usecase/adapter/Tauri query boundaries and narrowly affected desktop Graph controllers/transports using isolated synthetic documents/projections.
- 지배적 위험: stale relation projection re-exposes deleted current, mismatched Global/Local interpretation, UI filtering from identity/path/body rather than authoritative metadata.
- 선택한 방법론·패턴: confirm current-source test identity and affected dirty source before rerunning; uncovered gaps follow RED→GREEN→REFACTOR. No tag/layout work in this task.
- 검증 근거·종료 기준: source/catalog/projection read contracts, deleted/stale/orphan/existing-only behavior, relation cleanup and restart parity; synchronize owning indexes and PROJECT REQ-09 without claiming package evidence.

## 검증
- [x] BASELINE: domain/usecase/adapter/Tauri/desktop source indexes and graph source/test identities inspected.
- [x] GREEN: usecase 23/23, adapter 9/9, Tauri Global/Local graph 12/12, desktop graph query/refresh/transport 48/48 passed.
- [x] REFACTOR: no behavior-preserving cleanup was required; no production behavior changed.
- [x] DOCS: usecase/adapter/Tauri test indexes and PROJECT REQ-09 synchronized.
- [x] REVIEW: catalog and relation authority are separate, stale/deleted projections cannot resurrect nodes, existing-only/orphan filters remove dangling edges, and Graph test asserted bounded 1,000-document page latency; `git diff --check` is recorded in active state.

## 결과
- 변경: 2026-10-02 current-source Graph authority/filter behavior was green. No production behavior or test code changed.
- 테스트: 92/92 focused cases — usecase 23, adapter 9, Tauri 12, desktop TypeScript 48. Synthetic-only; one usecase test enforces the existing ≤300ms 1,000-document page target.
- 문서: usecase/adapter/Tauri test indexes and PROJECT REQ-09 synchronized. No package receipt.
- 위험/다음: canonical tag parsing/shared safe-query matching and presentation-only preferences remain; Task 010 covers tag metadata and query matching.
