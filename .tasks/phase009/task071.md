# 작업 071: selected-engine release regression evidence
Status: Completed

## 목표와 범위
- [x] selected FTS5 current source의 locked/offline Rust workspace regression을 retained final exit으로 확인한다.
- [x] desktop assets와 current unsigned macOS package smoke를 재실행한다.
- 제외: signing/notarization, server deployment, deferred-platform release certification.

## 방법 선택
- 현재 순간: focused selected runtime passes and prior package evidence exists, but P1 release gate requires current full-workspace and package evidence.
- 대상 언어·실행 단위: Rust workspace, desktop TypeScript/assets and local Tauri unsigned package runner.
- 지배적 위험: cache/interrupted command or historical package result is reported as current selected-engine evidence.
- 선택한 방법론·패턴: retained-final-exit regression sequence with clean profile package smoke; do not infer signing/server status.
- 검증 근거·종료 기준: workspace, assets, package build and packaged smoke pass against current source; failure remains isolated without changing product behavior.

## 검증
- [ ] RED: historical evidence alone is insufficient for current release gate.
- [x] GREEN: desktop asset build, unsigned macOS `.app` build, packaged binary smoke, 932 TypeScript tests and retained `cargo test --workspace --locked --offline` final exit pass. The current package initial workflow passes with 200 samples (p95 37ms), 124 actions, 58 durable readbacks and 30 visual receipts; restart durable readback passes.
- [ ] REFACTOR: not applicable.
- [x] DOCS: release evidence status and the changed desktop source index are synchronized without claiming signing, notarization or server deployment.
- [x] REVIEW: no signed/notarized or server deployment claim.

## 결과
- 변경: packaged document creation waits for both Home readiness and an enabled action; attachment selection waits for an enabled control and reports a dedicated stable external-open failure stage.
- 테스트: assets -> PASS; TypeScript -> PASS (932); focused UI -> PASS (33); Rust packaged smoke contract -> PASS (29); package binary smoke -> PASS; `cargo test --workspace --locked --offline` retained final exit -> PASS (0); package initial UI -> PASS (200 samples, p95 37ms, 124 actions, 58 durable readbacks, 30 visual receipts); restart durable readback -> PASS (0 errors).
- 문서: `apps/desktop/src/source.md`, `README.md`, `PROJECT.md`, `ROADMAP.md`와 release evidence status를 synchronized.
- 위험/다음: P1 Definition of Done 항목별 evidence audit. Signing/notarization, server deployment 및 deferred platform certification은 범위 밖이다.
