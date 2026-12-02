# 작업 004: 첨부 import 실패와 재시작 복구
Status: Completed

## 목표와 범위
- [x] import state machine은 취소·staging/storage 오류·definite no-commit association 실패와 uncertain post-commit recovery를 서로 다른 상태로 보존한다.
- [x] 같은 operation identity 재시도·재시작은 durable asset 결과를 돌려주고 revision/association을 중복 생성하지 않는다.
- 제외: 이미 생성된 attachment의 독립 unlink/original lifecycle(다음 task), preview 레이아웃 및 package receipt.

## 방법 선택
- 현재 순간: domain transition, usecase compensation/startup recovery, checksummed operation repository와 Tauri runtime test가 이미 분리되어 있다. 최신 source index는 status contract를 설명하지만 coverage는 재실행 전이다.
- 대상 언어·실행 단위: Rust domain/usecase/filesystem adapter/Tauri local runtime 및 desktop TypeScript presenter/IPC tests.
- 지배적 위험: 링크 commit의 불확실성을 확정 실패로 취급해 중복 revision/link를 만들거나, 안전하지 않은 metadata/object cleanup을 수행할 수 있다.
- 선택한 방법론·패턴: 각 경계의 기존 실패 주입·restart characterization baseline을 먼저 실행하고, 남은 인수 공백에만 TDD 회귀를 추가한다.
- 검증 근거·종료 기준: synthetic profile에서 state/result, association count, current revision count, restart status 및 metadata cleanup readback을 직접 확인한다.

## 검증
- [x] BASELINE: domain, usecase recovery/import, durable adapter, Tauri import/selection and desktop controller/presenter/transport current-source suites passed.
- [x] GREEN: no production defect found in this slice; added runtime verification that imported bytes remain exactly readable through the preview port before and after process restart.
- [x] REFACTOR: Not required; only a readback assertion and source-index corrections were needed.
- [x] DOCS: replaced stale Tauri test-index receipt/task evidence with a responsibilities-only parent link and added `apps/desktop/src-tauri/tests/source.md`.
- [x] REVIEW: 103 current-source tests pass; tests assert safe response serialization, no definite-failure association, same-operation replay and exact object bytes. `git diff --check` passes.

## 결과
- 변경: Production behavior unchanged. `asset_import_operation_runtime_tests.rs` now verifies exact published bytes through `AssetPreviewReader` after import and restart.
- 테스트: domain 5, usecase 15, adapter 15, native import/selection 17, desktop asset controller/presenter/transport 51 — 103/103 PASS. Whole-package and targeted-file `rustfmt --check` report existing formatting differences outside this task's lines; no formatter was run. `git diff --check` PASS.
- 문서: `apps/desktop/src-tauri/source.md` and new `apps/desktop/src-tauri/tests/source.md` aligned to ownership and boundary, without historical receipt claims.
- 위험/다음: Phase 2 remains open for shared asset unlink, reference retention and exact original-byte preservation.
