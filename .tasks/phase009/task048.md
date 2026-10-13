# 작업 048: P1 desktop selected-index recovery design
Status: Completed

## 목표와 범위
- [x] desktop selected FTS5 projection corruption의 recovery ownership과 canonical rebuild handoff를 existing work/recovery contracts 기준으로 확정한다.
- [x] empty/new index를 healthy projection으로 노출하지 않는 최소 구현 경계를 정한다.
- 제외: destructive canonical migration, history scan fallback, package release claim.

## 방법 선택
- 현재 순간: task047 proves desktop runtime fails closed on corruption, while release smoke rebuilds only a fixture. Automatic recovery requires canonical current projection handoff, not merely deleting SQLite.
- 대상 언어·실행 단위: desktop composition, durable projection work/recovery contracts and selected FTS5 adapter.
- 지배적 위험: deleting a corrupt index yields an empty but apparently healthy search surface, or repair scans history/query-time canonical data.
- 선택한 방법론·패턴: read-only architecture audit before mutation; identify existing reindex/recovery ports and minimal TDD seam for `RecoveryRequired -> rebuilding -> verified`.
- 검증 근거·종료 기준: one bounded implementation task names owner, durable trigger, verified readback and failure response without inventing a second recovery system.

## 검증
- [x] RED: removing/reopening only SQLite creates an empty selected index; existing ready work would not necessarily be re-enqueued, so empty search could be incorrectly treated as healthy.
- [x] GREEN: `DesktopProjectionRuntime::reconcile_current` already uses canonical current-document catalog plus durable work/pointer to reset/enqueue projections. The recovery seam is bootstrap: detect open failure, create a new projection, reconcile each known workspace, run worker, then verify freshness/readback before declaring healthy.
- [x] REFACTOR: Not required: design audit only.
- [x] DOCS: task/state only; no contract mismatch in existing source index.
- [x] REVIEW: repair must retain a `RecoveryRequired`/unavailable state until reconcile and verified readback finish; no automatic recovery or release claim was added.

## 결과
- 변경: no product code; identifies existing canonical rebuild seam and missing bootstrap coordinator.
- 테스트: task047 desktop corruption characterization is the supporting executable evidence; source audit confirms `request_reindex` is document-scoped while `reconcile_current` is workspace-scoped canonical handoff.
- 문서: task/state only.
- 위험/다음: implementing bootstrap recovery needs an authoritative workspace enumeration owner and a durable recovery status/operation contract; do not delete/reopen SQLite as a standalone fix.
