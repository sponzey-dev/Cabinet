# 작업 030: 빠른 입력 창 제품 UI 정리
Status: Completed

## 목표와 범위
- [x] 작은 quick-capture window에서 잘리지 않는 입력·상태·행동 위계를 제공한다.
- [x] rebuilt macOS package에서 visual QA를 확인한다.
- 제외: capture IPC, draft/recovery 정책, Inbox authority 변경.

## 방법 선택
- 현재 순간: main-app 전역 `min-width`와 기본 control style 때문에 520px quick window가 잘린다.
- 대상 언어·실행 단위: React quick-capture presentation, scoped CSS, macOS window bounds.
- 지배적 위험: 디자인 변경 중 plain-text, keyboard save, safe/private IPC 경계를 손상시키는 것.
- 선택한 방법론·패턴: existing source contract의 RED→GREEN과 capability-scoped CSS.
- 검증 근거·종료 기준: focused UI contract, asset build, package build, visual package observation이 통과한다.

## 검증
- [x] RED: small-window hierarchy/style contract test failed before the redesign.
- [x] GREEN: dedicated header/editor/action hierarchy, non-scrolling outer surface, 520px window height and reduced-motion rule were added.
- [x] REFACTOR: existing capture/draft IPC and keyboard command remain unchanged.
- [x] DOCS: desktop source index records the scoped UI responsibility.
- [x] REVIEW: focused test, asset build, unsigned package build and whitespace gate pass.

## 결과
- 변경: Inbox context, large editable surface, byte budget, explicit keyboard hint and primary save action; main shell minimum width no longer applies to quick capture, and the 520px window contains the entire card without outer scrolling.
- 테스트: `node --test apps/desktop/tests/quick_capture_surface_contract_tests.ts` -> PASS (3); `cargo test -p cabinet-desktop-shell --test quick_capture_runtime_tests --locked` -> PASS (8); `node scripts/desktop_asset_builder.mjs` -> PASS; `../../node_modules/.bin/tauri build --bundles app` -> PASS.
- 문서: source index and loop records updated.
- 위험/다음: visual QA completed by the user; no functional contract was changed.
