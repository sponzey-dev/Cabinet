# 작업 005: 공유 첨부 연결 해제와 원본 보존
Status: Completed

## 목표와 범위
- [x] 문서 attachment unlink는 해당 association만 제거하고 문서 revision/history 계약을 지킨다.
- [x] 다른 문서 또는 Canvas가 같은 asset을 참조할 때 metadata와 원본 object가 restart 뒤에도 그대로 남는다.
- 제외: 사용자가 선택하는 destructive original purge 기능 추가; 현재 plan/REQ-04는 unlink의 안전성과 원본 분리를 검증한다.

## 방법 선택
- 현재 순간: `UnlinkAssetUsecase`는 association만 해제하고 metadata removal은 별도 reference-count-guarded usecase다. Tauri mutation runtime 테스트는 다른 문서·Canvas와 bytes 보존을 이미 다룬다.
- 대상 언어·실행 단위: Rust usecase, durable association/attachment adapters, Tauri runtime, desktop controller.
- 지배적 위험: attachment 해제를 파일 삭제로 취급해 다른 문서나 Canvas가 참조 중인 content-addressed object를 유실할 수 있다.
- 선택한 방법론·패턴: usecase idempotency와 native runtime restart readback을 기준선으로 실행; missing edge가 확인될 때만 재현 테스트와 최소 수정.
- 검증 근거·종료 기준: stale guard no-write, same-operation replay no extra revision, remaining refs와 exact object bytes가 process reopen 뒤 보존됨.

## 검증
- [x] BASELINE: usecase unlink/history, durable association/attachment runtime and Tauri restart readback suites inspected and run.
- [x] GREEN: added `stale_unlink_preserves_current_revision_association_metadata_and_object_bytes`; stale expected version is a no-write conflict that preserves link, metadata and bytes.
- [x] REFACTOR: Not required; only regression coverage was missing.
- [x] DOCS: Not required: ownership and boundaries were unchanged and `apps/desktop/src-tauri/tests/source.md` already indexes the suite's unlink/restart responsibility.
- [x] REVIEW: 31 Rust tests pass; shared-reference Tauri coverage confirms another document, Canvas node, metadata and exact object bytes survive runtime reopen. Desktop controller's 29 attachment tests also pass from task004; `git diff --check` passes.

## 결과
- 변경: Production behavior unchanged; Tauri integration now explicitly proves stale unlink leaves current revision, association, metadata and exact object bytes unchanged.
- 테스트: usecase 13/13, adapter 10/10, Tauri attachment mutation 8/8, desktop asset controller 29/29 current-source PASS. `git diff --check` PASS. File/package `rustfmt --check` still reports older unrelated assertion formatting; changed lines match formatter output.
- 문서: Not required for public behavior; current native-test source index remains accurate.
- 위험/다음: destructive original purge is intentionally not added; continue verifying the supported native attachment preview/inspector behavior and then close Phase 2 evidence.
