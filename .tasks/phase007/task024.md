# 작업 024: Graph keyboard pan zoom context clear
Status: Completed

## 목표와 범위
- [x] `+/-`를 50~200% bounded zoom으로 연결한다.
- [x] arrow와 Shift+arrow를 서로 다른 bounded camera pan으로 연결한다.
- [x] Escape clear와 Shift+F10 context request를 focused semantic node에 연결한다.
- 제외: context action menu presentation, preference persistence 변경

## 선행 결과
- Task 023은 pointer click/drag gesture를 안정화했다.
- visual host에는 roving semantic focus와 button zoom만 있고 stage keyboard command가 없다.

## 검증
- [x] RED: pure key mapping과 host keyboard surface assertion이 실패한다.
- [x] GREEN: orchestrator camera/clear APIs와 host handler를 연결한다.
- [x] REFACTOR: semantic list focus 이동과 stage pan event가 중복 실행되지 않는다.
- [x] DOCS: Not required - Phase 3 keyboard 계약 구현이다.
- [x] REVIEW: input/textarea/contenteditable key event를 가로채지 않고 dispose 후 무시한다.

## 결과
- 변경: pure keyboard command mapper, bounded camera pan, 50~200% zoom, Escape clear와 Shift+F10 context request를 연결했다.
- 테스트: interaction/accessibility/Sigma/orchestrator 29/29 PASS, desktop asset build PASS.
- 문서: Not required
- 위험/다음: context request를 표시할 실제 action menu가 아직 없다.
