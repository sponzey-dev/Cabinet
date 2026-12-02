# 작업 002: exact asset Search presence와 삭제 readback
Status: Completed

## 목표와 범위
- [x] selected FTS5와 legacy local index가 exact workspace/asset identity presence Port를 구현한다.
- [x] 삭제가 orphan/duplicate FTS row와 key/resource 잔존을 정리하고 다른 asset/workspace를 보존한다.
- 제외: participating worker claim/reservation, Tauri/runtime/UI/package.

## 방법 선택
- 현재 순간: presence Port는 있으나 구현체가 없다. FTS5 삭제는 key rowid만 사용해 orphan row를 놓치고 잘못된 key로 다른 target을 지울 수 있다.
- 대상 언어·실행 단위: Rust cabinet-platform selected SQLite FTS5, cabinet-adapters legacy local index.
- 지배적 위험: text search miss 또는 부분 key cleanup을 durable absence로 오인.
- 선택한 방법론·패턴: TDD, exact identity multi-projection readback, canonical-target cleanup, typed SQL failures; 정상 upsert rowid fast path 유지.
- 검증 근거·종료 기준: restart/scoping/orphan/duplicate/key mismatch/SQL error tests 및 기존 FTS5 regression PASS.

## 검증
- [x] RED: missing FTS5/local presence impl; minimal presence 뒤 2 PASS/3 FAIL로 orphan/duplicate/mismatched-key 삭제 공백 재현.
- [x] GREEN: functional presence 5/5, selected existing 28/28 및 legacy 4/4 PASS.
- [x] REFACTOR: normal upsert keyed fast path 유지, 삭제만 exact identity cleanup; 10k metadata release p95 PASS.
- [x] DOCS: platform/adapter index, exact readback boundary, 주요 문서와 plan Phase 1 상태.
- [x] REVIEW: no MATCH/current metadata fallback, orphan-positive 또는 typed SQL error, wrong-rowid target guard; diff check PASS.

## 결과
- 변경: selected FTS5와 legacy presence Port, FTS/key/resource 잔존 확인, scoped delete-only orphan cleanup와 locator target guard.
- 테스트: selected 4 suites 33/33 + legacy 4/4; release/serial performance 1/1 PASS. 10k in-memory asset metadata/5 warmups/20 samples, exact positive/absence p95 0.005/1.486ms, delete+absence 2.933ms (macOS 27.0.1 arm64/rustc 1.94.0). 별도 preview/command regression 20/20 PASS. Database-file restart와 missing-table tests는 functional suite이며 성능 fixture는 in-memory다.
- 문서: source indexes/계약/PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE current scope 동기화. 최신 package evidence는 아직 없음.
- 위험/다음: mutation claim/reservation 및 stale worker/rebuild는 Phase 2에서 조립.
