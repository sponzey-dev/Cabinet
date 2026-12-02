# 작업 064: P1 clean app-data packaged UI smoke
Status: Completed

## 목표와 범위
- [ ] current unsigned macOS package에서 existing automated packaged UI smoke를 fresh temporary profile로 실행한다.
- [ ] initial/restart output의 clean initialization, durable readback, error and exit evidence를 보존한다.
- 제외: 사용자 app-data 변경, code signing/notarization, UI 기능 변경, license selection.

## 방법 선택
- 현재 순간: package build와 non-UI binary smoke는 통과했지만 current fingerprint의 automated packaged WebView/clean-data evidence는 아직 없다.
- 대상 언어·실행 단위: packaged macOS app executable and its built-in smoke state machine.
- 지배적 위험: user data에 쓰거나 GUI window가 끝나지 않아 local package build를 release evidence로 오인하는 것.
- 선택한 방법론·패턴: `mktemp -d` isolated profile, retained command output, existing self-terminating smoke stage only.
- 검증 근거·종료 기준: smoke passes its bounded state machine with exit 0 and records clean initialization/restart readback; otherwise retain stable failure code without product change assumption.

## 검증
- [x] RED: initial fresh-profile smoke reproduced a Canvas note readiness race (`PHASE012_PACKAGED_UI_CANVAS_NOTE_FAILED`); a later run reproduced archived Canvas being treated as mutable-ready during visual collection.
- [x] GREEN: mutable Canvas readiness now requires a revision plus enabled note action; visual Canvas readiness accepts archived-but-rendered Canvas. Focused smoke/collector tests pass (37), and restart durable attachment/text readback passes (exit 0).
- [ ] REVIEW: final fresh-profile initial run collected all visual and accessibility evidence but fails later in Canvas recovery (`PHASE012_PACKAGED_UI_CANVAS_FAILED`); preserve the failure as a separate next task rather than claiming the clean-data gate passed.

## 결과
- 변경: packaged smoke distinguishes mutation-ready Canvas from visible archived Canvas; visual collection timeout covers the route readiness bound.
- 테스트: focused `packaged_ui_smoke_tests.ts` + `packaged_visual_evidence_collector_tests.ts` -> PASS (37); unsigned macOS package rebuild -> PASS; fresh initial smoke still FAIL after visual evidence at `PHASE012_PACKAGED_UI_CANVAS_FAILED`; restart smoke -> PASS (exit 0).
- 문서: `apps/desktop/src/source.md` updated for smoke/visual collection boundaries.
- 위험/다음: task065 must diagnose/fix the remaining Canvas recovery stage before clean-data release evidence can pass; owner license decision and final engine selection remain blocked.
