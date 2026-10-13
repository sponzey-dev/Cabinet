# 작업 066: packaged recovery failure-stage contract
Status: Completed

## 목표와 범위
- [ ] packaged initial smoke result가 generic Canvas error 대신 exact stable recovery substage를 보존한다.
- [ ] exact substage에서 source-owned Canvas fix 또는 independent blocker를 결정한다.
- 제외: 라이선스 선택, engine final selection, 사용자 데이터 변경.

## 방법 선택
- 현재 순간: recovery workflow sets a substage before the corrupt fixture invoke but native report still maps its failure to the generic Canvas code.
- 대상 언어·실행 단위: Tauri packaged smoke result mapper and Canvas recovery workflow.
- 지배적 위험: presentation error detail에 raw exception/path를 노출하거나 generic result만으로 product cause를 추정하는 것.
- 선택한 방법론·패턴: stable enum/substage mapping contract with no raw error payload, then fresh-profile reproduction.
- 검증 근거·종료 기준: failing recovery operation returns a stable phase-specific code; focused contract and fresh package smoke distinguish it.

## 검증
- [x] RED: package output exposed `failure_stage=Canvas`, proving the failure was the post-lifecycle route acceptance loop, not recovery.
- [x] GREEN: archived Canvas uses visible readiness for route/visual evidence while mutable workflows retain enabled-note readiness; full fresh smoke passes.
- [x] REVIEW: focused test PASS (32), unsigned package initial PASS (200 samples, p95 33ms, error 0) and restart PASS; targeted diff check passes.

## 결과
- 변경: packaged Canvas state distinctions and safe failure-stage output support reliable clean-profile evidence.
- 테스트: full packaged initial/restart PASS.
- 위험/다음: owner license decision and final engine selection remain blocked.
