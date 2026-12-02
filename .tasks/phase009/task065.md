# 작업 065: packaged Canvas recovery smoke failure diagnosis
Status: Completed

## 목표와 범위
- [ ] fresh-profile packaged initial smoke의 `PHASE012_PACKAGED_UI_CANVAS_FAILED`를 recovery workflow까지 분리 재현한다.
- [ ] P1에 관련된 최소 fix 또는 independent failure record를 확정한다.
- 제외: 라이선스 선택, engine final selection, 사용자 데이터 변경.

## 방법 선택
- 현재 순간: Canvas mutation/visual/restart evidence는 통과했으나 full initial smoke의 후속 Canvas recovery stage가 stable failure code로 끝난다.
- 대상 언어·실행 단위: packaged UI smoke Canvas recovery workflow.
- 지배적 위험: earlier visual fix를 full clean-data pass로 오인하거나 unrelated Canvas failure를 P1 search failure로 단정하는 것.
- 선택한 방법론·패턴: retained temporary-profile reproduction, focused recovery contract, TDD only after exact failing readiness/state condition is identified.
- 검증 근거·종료 기준: failure stage is narrowed to a source/test contract; a fix requires focused and fresh-profile package evidence, otherwise the independent blocker remains explicit.

## 검증
- [x] RED: fresh-profile rerun reaches 120 actions, 58 durable readbacks, all 30/10 visual receipts and 203/203 accessibility controls before reproducing `PHASE012_PACKAGED_UI_CANVAS_FAILED` after Canvas lifecycle/recovery starts.
- [x] GREEN: the prior mutation-ready/archived-visual Canvas fixes are retained; focused smoke/collector tests pass (37), but the current result protocol still collapses the first recovery invoke/Home-transition failure into the generic Canvas code.
- [x] REVIEW: package rerun is retained as exit 1 and isolated profile moved to Trash. Failure remains separate from P1 search recovery and cannot certify clean-data initial UI evidence.

## 결과
- 변경: recovery workflow now records `canvasRecoveryDetect` before the corrupt fixture invoke, but the native result mapper still emits the legacy generic Canvas error.
- 테스트: `node --experimental-strip-types --test apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/packaged_visual_evidence_collector_tests.ts` -> PASS (37); fresh unsigned package initial smoke -> FAIL (exit 1, generic Canvas code after otherwise complete visual/accessibility evidence); targeted `git diff --check` -> PASS.
- 위험/다음: task066 should make the packaged smoke result preserve the exact stable recovery substage, then reproduce and fix only the owning boundary. Owner license decision and final engine selection remain blocked.
