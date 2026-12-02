# 작업 006: 첨부 preview와 inspector 기하 인수
Status: Completed

## 목표와 범위
- [x] 지원 이미지·텍스트 preview가 폭 275px·600px에서 frame 안에 표시되고 metadata/title을 가리거나 inspector를 넘치지 않는다.
- [x] 좁은 stacked layout의 preview와 refresh action이 화면에 도달 가능하고 기존 attachment import/unlink evidence와 함께 REQ-04를 닫는다.
- 제외: 새 preview format, UI redesign, package receipt, 사람 GUI 승인.

## 방법 선택
- 현재 순간: React surface와 production stylesheet에 geometry oracle이 존재하지만 `dist/styles.css`가 source stylesheet와 다르므로 build identity freshness를 보장할 필요가 있다.
- 대상 언어·실행 단위: desktop TypeScript React presentation, generated desktop CSS, isolated headless Chromium.
- 지배적 위험: intrinsic image 또는 긴 text가 inspector metadata/action과 겹치거나 화면 밖에 두는데 stale CSS가 이를 숨길 수 있다.
- 선택한 방법론·패턴: source asset builder로 ignored `dist/`를 재생성한 뒤 current-source geometry 및 presentation regression baseline을 실행한다; failure가 없어 production 변경은 하지 않는다.
- 검증 근거·종료 기준: image decode/aspect/contain, text scroll, title separation, inspector bounds, responsive visibility, action hit assertions 통과.

## 검증
- [x] BASELINE: `apps/desktop/tests/source.md`와 geometry/presentation test contracts 확인; `dist/` generated/ignored임을 확인.
- [x] GREEN: `buildDesktopAssets(process.cwd())`로 현재 source CSS를 재생성하고 geometry + exploration surface tests 실행.
- [x] REFACTOR: Not required; source behavior already met the contract.
- [x] DOCS: Phase 2 completion and REQ-04 current-source evidence synchronized in plan, PROJECT, README, ROADMAP, and SCHEDULE; no package receipt added.
- [x] REVIEW: geometry/presentation 35/35 PASS against freshly rebuilt CSS; `git diff --check` PASS.

## 결과
- 변경: Production source unchanged; Phase 2 plan now includes supported preview/inspector geometry, and active progress docs reflect verified completion.
- 테스트: `node --experimental-strip-types --test --test-concurrency=1 --test-reporter=spec apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts apps/desktop/tests/desktop_attachment_inspector_geometry_tests.ts` -> 35/35 PASS after asset rebuild.
- 문서: plan, PROJECT REQ-04 and active progress in README/ROADMAP/SCHEDULE updated; no source index change because source ownership did not change.
- 위험/다음: automated geometry does not replace human GUI approval or a new `.app`/DMG receipt. Begin Phase 3 current/history and diff contracts.
