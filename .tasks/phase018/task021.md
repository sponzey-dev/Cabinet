# 작업 021: Canvas archive와 corrupt recovery
Status: Completed

## 목표와 범위
- [x] Archive is terminal/read-only and remains archived after native runtime restart; its Graph relation projection is removed and cannot be restored by reopening.
- [x] Corrupt current pointer recovers only to the latest valid supported revision; unrecoverable, corrupt and future-schema state returns explicit recovery-required without overwriting evidence.
- [x] Recovery logging exposes only bounded Canvas identity/revision, never Canvas body/content.
- 제외: target deletion lifetime, geometry/viewport persistence, package/GUI acceptance.

## 방법 선택
- 현재 순간: source indexes point to usecase `canvas_recovery`, durable repository latest-valid revision handling, and native runtime archive/corruption tests. Existing suites include terminal archive, corruption/future schema and current-pointer recovery cases.
- 대상 언어·실행 단위: Rust recovery usecase, durable Canvas repository adapter and native Tauri runtime integration tests using temporary roots.
- 지배적 위험: archived state may be mutated/resurrected, or corruption recovery may follow unsafe/unsupported data and silently replace user state.
- 선택한 방법론·패턴: inspect revision discovery, archive pointer and recovery outcome mapping; run the owning synthetic suites; change only a reproducible safety defect.
- 검증 근거·종료 기준: latest valid supported revision is read after reopen, archive stays terminal and relation-free, invalid/future/corrupt-only state fails closed without data overwrite or content leakage.

## 검증
- [x] BASELINE: inspected repository recovery and archive persistence branches and their focused tests.
- [x] GREEN: usecase recovery suite — 2/2 PASS.
- [x] GREEN: durable Canvas repository suite — 8/8 PASS, including archive catalog filtering, future/corrupt rejection and latest-valid restart recovery.
- [x] GREEN: native Canvas runtime suite — 10/10 PASS, including archive/Graph relation removal, corrupt/future `RecoveryRequired` and corrupt pointer restart recovery.
- [x] REFACTOR: no product code change; all current safety contracts passed.
- [x] DOCS: no source index changes needed.
- [x] REVIEW: temporary synthetic roots only; targeted `git diff --check` PASS.

## 결과
- 변경: no production source changes; archive lifecycle and corruption recovery boundaries passed.
- 테스트: usecase 2/2, durable repository 8/8, native runtime 10/10 (20/20 total).
- 문서: source indexes remain accurate; no product behavior changed.
- 위험/다음: task021 does not directly certify target deletion safety or that derived Canvas relation cleanup leaves document/asset ownership unchanged; verify those next.
