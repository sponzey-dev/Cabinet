# 작업 062: P1 desktop TypeScript/assets regression evidence
Status: Completed

## 목표와 범위
- [ ] current desktop TypeScript regression suite와 bundled asset build의 retained final exit를 확보한다.
- 제외: UI 기능 변경, package configuration 변경, 라이선스 선택.

## 방법 선택
- 현재 순간: Rust workspace 및 unsigned macOS package smoke는 current source에서 통과했지만 P1 release gate는 desktop TypeScript/assets evidence도 요구한다.
- 지배적 위험: Rust-only regression이 frontend transport, safe presenter 또는 bundled asset contract 회귀를 가리는 것.
- 선택한 방법론·패턴: README가 지정한 Node built-in TypeScript test command와 asset builder를 별도 retained transcript로 실행한다.
- 검증 근거·종료 기준: 두 명령 모두 exit 0이거나, 실패를 source fingerprint와 함께 분리해 P1 search change로 임의 귀속하지 않는다.

## 검증
- [x] RED: initial retained TypeScript run failed only because the static projection transport contract still required the replaced `DesktopProjectionRuntime::new` constructor.
- [x] GREEN: the contract now requires `DesktopProjectionRuntime::open_or_recover`; focused test and asset builder pass.
- [x] REVIEW: corrected retained TypeScript suite -> PASS (928/928, exit 0); retained `node scripts/build_desktop_assets.mjs` -> PASS (exit 0); targeted `git diff --check` -> PASS.

## 결과
- 변경: desktop static transport contract follows the recovery-aware projection runtime bootstrap.
- 테스트: first `node --experimental-strip-types --test apps/desktop/tests/*.ts` -> FAIL (stale constructor assertion); focused `desktop_projection_transport_contract_tests.ts` -> PASS (2); corrected full suite -> PASS (928); asset builder -> PASS.
- 위험/다음: final engine selection은 owner license 결정 전 provisional 상태를 유지한다. Clean app-data/rebuild release evidence remains independently auditable.
