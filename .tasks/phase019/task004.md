# 작업 004: backup/restore 소유권·복구·재시작
Status: In Progress

## 목표와 범위
- [ ] Restore stages and validates before mutating live workspace; cancel/invalid input preserves current authoritative data.
- [ ] Interrupted apply rolls back or remains explicitly recoverable without losing current/history/assets/associations.
- [ ] Successful backup→restore and projection rebuild reopen consistently across a separate process.
- 포함: supported schema 1/2 restore, operation lifecycle, ownership boundaries and current local app binary smoke.
- 제외: new backup formats, external/cloud destinations, package receipt/final bundle identity (Phase 4), user data.

## 방법 선택
- 현재 순간: adapter tests cover prepare validation, schema-1 capture cleanup, apply/rollback, cancel, interruption recovery, corrupt/missing rollback evidence and symlink safety. Tauri E2E covers shared asset association, bytes, Canvas and Graph edges; packaged binary smoke covers a separate-process preservation flow. Explicit live-data equality assertions on cancel and invalid-package retry are missing.
- 대상 언어·실행 단위: Rust adapter/usecase/Tauri integration and `cabinet-desktop-shell` process smoke; isolated synthetic profiles only.
- 지배적 위험: cancellation or invalid package mutates authoritative data, partial restore appears successful, or recovered current data diverges from assets/Canvas/Graph/search.
- 선택한 방법론·패턴: strengthen missing no-write assertions first, then run all focused store/runtime/restart tests; production changes only if an assertion exposes a defect.
- 종료 기준: canceled/invalid operations preserve exact live bytes; successful/recovered flows pass durable and separate-process readback; support remains macOS personal-local without package identity claims.

## 검증
- [ ] BASELINE: run package/restore adapter tests, Tauri backup/recovery E2E and existing binary process smoke.
- [ ] RED: strengthen cancellation and invalid-package no-write assertions before changing implementation.
- [ ] GREEN: focused adapter, usecase, Tauri and child-process suites pass.
- [ ] REFACTOR: only if a demonstrated code gap requires it; keep behavior changes separate from tidy work.
- [ ] DOCS: sync source indexes and PROJECT/plan evidence; artifact receipt stays in `MVP_RELEASE.md` only after Phase 4 build.
- [ ] REVIEW: current/history/assets/associations and projection authority verified; targeted formatting and `git diff --check` pass.

## 결과
- 변경:
- 테스트:
- 문서:
- 위험/다음:
