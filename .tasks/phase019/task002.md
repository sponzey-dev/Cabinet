# 작업 002: 첫 실행·문서 저장소 migration 경계
Status: Completed

## 목표와 범위
- [x] 빈 격리 profile은 권위 저장소를 자동 초기화하고 재호출 시 멱등이다.
- [x] 현재 지원 legacy 문서 버전/포인터 tree는 history/current를 보존해 승격한다.
- [x] 손상·future marker·symlink 입력은 fail-closed이며 기존 저장소를 바꾸지 않는다.
- 포함: REQ-14 local document-store initialization/migration, runtime ordering, revision-number migration.
- 제외: backup manifest schema 1/2 (Phase 3), package/process receipt (Phase 4), arbitrary user data, 새 호환 형식.

## 방법 선택
- 현재 순간: Tauri migration tests cover clean init, legacy current/history readback, repeat/partial resume, conflict, corruption, nested symlink and future marker. Adapter tests cover marker validation and revision assignment. No regression test covers a dangling symlink at a legacy root.
- 대상 언어·실행 단위: Rust `cabinet-adapters` tests and Tauri migration/upgrade tests; isolated synthetic temp roots.
- 지배적 위험: dangling legacy-root symlink is hidden by `Path::exists()` and may be treated as empty first-run, mutating authoritative roots despite corrupt-input fail-closed contract.
- 선택한 방법론·패턴: write a failing isolated regression first; validate current supported migration and restart readback; apply the smallest adapter-only correction; keep backup package and packaged identity claims separate.
- 종료 기준: empty-init and supported legacy migration remain idempotent; dangling/corrupt/future/conflicting input returns an explicit error without creating/replacing authoritative data; focused suites pass and evidence is synchronized.

## 검증
- [x] BASELINE: code and tests confirmed; adapter/Tauri migration suites pass before adding the missing regression.
- [x] RED: dangling symlink regression failed as `NoLegacyData`, exposing false clean-profile detection.
- [x] GREEN: symlink-aware detection passes; clean/legacy/conflict/corrupt/future/partial-resume cases remain green.
- [x] REFACTOR: minimal adapter-only helper uses `symlink_metadata`; no behavior outside migration boundary changed.
- [x] DOCS: adapter source index and PROJECT/README/ROADMAP/SCHEDULE/plan distinguish source evidence from package receipt.
- [x] REVIEW: isolated roots remained intact on rejected inputs; changed Rust files pass rustfmt; `git diff --check` passes.

## 결과
- 변경: `LocalDocumentStoreMigration` now detects dangling legacy-root symlinks instead of misclassifying them as an empty profile; the rejected case does not initialize authoritative roots. Added a separate-process clean-init and legacy migration readback regression.
- 테스트: adapter suites 27/27 and Tauri migration/upgrade suites 10/10 passed. This covers clean init, supported legacy migration/current+history readback, revision-number idempotence, process restart, conflict, partial resume, corruption, future marker and nested/dangling symlinks. Targeted `rustfmt --check` passed.
- 문서: adapter source index, PROJECT REQ-14, README, ROADMAP, SCHEDULE and plan synchronized. `MVP_RELEASE.md` unchanged; no artifact receipt was created.
- 위험/다음: latest app/DMG identity and packaged probe remain Phase 4. Proceed to Phase 3 backup package schema validation, restore ownership and failure/restart preservation.
