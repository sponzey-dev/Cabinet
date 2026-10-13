# 작업 002: packaged 삭제·재시작 보존 흐름
Status: Completed

## 목표와 범위
- [x] 합성 macOS package smoke에서 current 문서 삭제 후 Home/Search/link/Graph projection을 drain하고, 별도 process 재시작 뒤 삭제 문서 current 부재와 version history 보존을 읽는다.
- [x] 공유 asset을 두 문서가 참조한 상태에서 하나를 삭제해도 남은 문서 association, asset metadata/object bytes와 Canvas 참조가 동일한 receipt의 재시작 뒤 보존된다.
- 제외: clean-machine/다른 컴퓨터/사람 GUI, 실제 user profile/Keychain, 새 UI 흐름, history purge 또는 asset 원본 삭제 정책.

## 방법 선택
- 현재 순간: native runtime regression은 shared asset/history 보존을 통과했지만 실제 packaged process 종료·재시작 시나리오에 document delete는 아직 연결되지 않았다.
- 대상 언어·실행 단위: Rust packaged smoke/runtime, TypeScript Node package probe orchestration와 evidence contract; 기존 Tauri CLI smoke 경계.
- 지배적 위험: probe가 fresh package와 restarted process를 다른 source/app/DMG receipt로 묶거나 deletion 후 일부 projection/history/object를 오판할 수 있다.
- 선택한 방법론·패턴: synthetic-profile integration TDD. 같은 named temp child만 사용하고 fresh build receipt→initial smoke→process exit→restart readback→receipt recheck 순서를 유지한다.
- 검증 근거·종료 기준: exact current absent, history preserved, projection absent, shared current reference/object/meta present after a real new process; same source/app/DMG identity remains unchanged.

## 검증
- [x] RED: updated exact package success markers first; `packaged_data_preservation_smoke_tests` failed because initial smoke still emitted the old restore/backup-only marker.
- [x] GREEN: packaged CLI performs expected-version guarded delete, drains projection work, then a distinct process asserts current absence, history count, surviving shared asset/Canvas readback, and Graph projection removal.
- [x] REFACTOR: no orchestration rewrite; the existing two-stage initial/restart probe contract was extended with explicit markers.
- [x] DOCS: Tauri runtime/test and script source indexes plus PROJECT, README, ROADMAP, SCHEDULE, MVP_RELEASE and active plan synchronized.
- [x] REVIEW: direct named temp profiles, fixed synthetic IDs/bytes, known-root cleanup, timeout/exit behavior, repeated receipt identity and bounded outputs verified. No user data or Keychain used.

## 결과
- 완료일: 2026-10-01
- 변경: extended current preservation workflow after backup restore with guarded delete/projection drain; added durable post-restart assertions for current absence/history/shared asset/Canvas/Graph. Production delete semantics were already correct, so no production behavior changed.
- 테스트: `cargo test -p cabinet-desktop-shell --test packaged_data_preservation_smoke_tests --locked --offline --quiet` 1/1 PASS; `node --experimental-strip-types --test apps/desktop/tests/unsigned_macos_package_probe_tests.ts` 14/14 PASS; fresh arm64 unsigned package same-receipt probe `initial,restart,preservation,preservation_restart,rest` PASS. Previous focused REQ-08 baseline: Rust 28 tests and desktop TypeScript 85 tests PASS; task001's shared asset/history runtime reopen suite 7/7 PASS.
- 문서: source indexes and project status documents updated. Receipt and full identity are in `.tasks/task002-local-delete-restart-final-receipt.json` and `MVP_RELEASE.md`.
- 위험/다음: Phase 1 is complete for the synthetic macOS personal-local feature contract only. Continue with Phase 2 document create/edit/save canonical-source readback; no clean-machine, other-computer, production Keychain or human GUI claim.
