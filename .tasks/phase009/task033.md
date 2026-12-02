# 작업 033: P1 final selected-adapter release evidence audit
Status: Completed

## 목표와 범위
- [x] current selected FTS5 composition is covered by clean-install, repair and workspace regression evidence required for P1 release review.
- [x] distinguish passed focused evidence from missing package or full-workspace release gates.
- 제외: listener deployment, new platform certification, unrelated UI changes.

## 방법 선택
- 현재 순간: task031 measured selected local/shared search and freshness; task032 synchronized status documents.
- 대상 언어·실행 단위: Rust release smoke, clean-install/recovery tests and current P1 focused test commands.
- 지배적 위험: older non-FTS smoke or a narrow test is misrepresented as final P1 release proof.
- 선택한 방법론·패턴: evidence audit first; only add a failing regression test or minimal repair when a selected-adapter gap is demonstrated.
- 검증 근거·종료 기준: each P1 final gate is mapped to a current command/result or recorded as a remaining concrete gap.

## 검증
- [x] RED: final P1 gate audit found selected FTS5 smoke coverage, but no current package run and no completed full-workspace result.
- [x] GREEN: clean-install, startup repair, MVP end-to-end and durable FTS5 projection reopen tests pass against selected adapter.
- [x] REFACTOR: Not required: evidence audit exposed no selected-adapter behavior defect.
- [x] DOCS: task/state record focused evidence and remaining gates; no source contract changed.
- [x] REVIEW: macOS package certification and shared offline evidence remain separate; no deployment claim added.

## 결과
- 변경: None (evidence audit only).
- 테스트: PASS `cargo test --locked --offline -p cabinet-platform --test clean_install_smoke --test startup_repair_smoke --test mvp_end_to_end_smoke --test fts5_document_projection_runtime_tests` (5). `cargo test --workspace --locked --offline` compiled then was interrupted during test execution after Cargo had no active child; it is not PASS evidence.
- 문서: Not required: no public/source contract changed; task/state updated.
- 위험/다음: rerun full workspace in a reproducible isolated target and run current macOS package gate before a final P1 release claim.
