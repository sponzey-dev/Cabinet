# 작업 022: viewer mode 기반 single-click decision
Status: Completed

## 목표와 범위
- [x] 공통 policy에 mode-aware click event를 추가한다.
- [x] Graph global/local click은 navigable node를 한 번 activation한다.
- [x] Canvas click은 activation 없이 selection만 만들고 Sigma double-click 의존을 제거한다.
- 제외: drag threshold, keyboard pan/zoom, context menu UI

## 선행 결과
- Task 021은 production orchestrator에서 interaction policy를 사용한다.
- 실제 Sigma runtime은 click selection과 double-click activation을 별도로 방출한다.

## 검증
- [x] RED: Graph/Canvas click decision과 orchestrator callback assertion이 실패한다.
- [x] GREEN: NodeSelected를 capability 기반 click decision으로 처리한다.
- [x] REFACTOR: 실제 Sigma double-click listener를 제거해 중복 activation을 막는다.
- [x] DOCS: Not required - Phase 3 single activation 계약 구현이다.
- [x] REVIEW: non-navigable Graph node와 dispose 후 event가 activation되지 않는다.

## 결과
- 변경: mode-aware `ClickRequested` policy를 추가하고 Graph는 activation, Canvas는 selection으로 매핑했으며 Sigma double-click listener를 제거했다.
- 테스트: interaction/orchestrator/Sigma/accessibility 27/27 PASS, desktop asset build PASS.
- 문서: Not required
- 위험/다음: drag 종료 직후 click 억제와 threshold가 browser runtime에 아직 없다.
