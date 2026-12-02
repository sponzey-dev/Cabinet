# 작업 021: 공통 hover/context interaction controller 연결

Status: Completed

## 목표와 범위

- [x] orchestrator가 hover enter/leave를 pure interaction policy로 처리한다.
- [x] hover neighborhood emphasis와 clear 시 base selected/center emphasis 복원을 구현한다.
- [x] context/background request를 optional semantic callback으로 전달한다.
- 제외: context menu React UI, drag threshold, keyboard pan/zoom

## 선행 결과

- Task 020은 Sigma transient event를 renderer port로 전달한다.
- interaction policy는 단위 테스트에만 있고 production orchestrator가 사용하지 않는다.

## 검증

- [x] RED: hover emphasis/clear, context/background callback과 no-layout assertion이 실패한다.
- [x] GREEN: transient decision만 renderer update/callback으로 적용한다.
- [x] REFACTOR: base model과 transient rendered model을 분리해 position/camera를 보존한다.
- [x] DOCS: Not required - 계획의 Phase 3 계약을 구현한다.
- [x] REVIEW: unknown/disposed node event를 무시하고 internal identity를 표시하지 않는다.

## 결과

- 변경: orchestrator가 pure interaction policy로 transient 강조와 context/background decision을 처리하며 base model을 별도 보존한다.
- 테스트: interaction/Sigma/orchestrator 21/21 PASS, desktop asset build PASS.
- 문서: Not required
- 위험/다음: click은 아직 Sigma selection과 double activation으로 분리돼 있다. 다음 작업에서 mode-aware single click으로 통합한다.