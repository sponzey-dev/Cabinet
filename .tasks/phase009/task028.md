# 작업 028: Desktop asset FTS5 tombstone handoff
Status: Completed

## 목표와 범위
- [x] desktop asset lifecycle delete/tombstone work를 selected FTS5 worker가 처리한다.
- [x] 삭제 후 재시작해도 asset search와 opaque resource resolution에 남은 결과가 없음을 regression으로 고정한다.
- 제외: network listener, shared deployment, permission UI redesign.

## 방법 선택
- 현재 순간: import upsert work reaches selected FTS5 through the desktop projection runtime; delete handoff is not covered at this boundary.
- 대상 언어·실행 단위: Rust Tauri desktop asset lifecycle/projection composition and focused regression.
- 지배적 위험: current metadata 삭제 뒤 stale FTS resource or result survives a restart.
- 선택한 방법론·패턴: TDD, existing lifecycle tombstone and selected asset worker contracts.
- 검증 근거·종료 기준: lifecycle delete work removes the selected FTS5 entry and opaque resource map across reopen.

## 검증
- [x] RED: desktop reader work had no lifecycle tombstone/reopen coverage.
- [x] GREEN: complete removal queues tombstone and desktop worker removes FTS5 result and opaque resource map after reopen.
- [x] REFACTOR: unlink remains association-only; complete removal remains the separate lifecycle usecase.
- [x] DOCS: Not required: source responsibility and public command contracts are unchanged.
- [x] REVIEW: focused restart regression verifies current-only result removal and safe opaque mapping.

## 결과
- 변경: tombstone behavior is covered through durable lifecycle and desktop selected-worker composition.
- 테스트: `cargo test --locked --offline -p cabinet-desktop-shell --test asset_import_operation_runtime_tests` -> PASS (10)
- 문서: Not required: no new public command or source ownership.
- 위험/다음: v2 FTS5 search resources need to resolve through the matching current-read adapter.
