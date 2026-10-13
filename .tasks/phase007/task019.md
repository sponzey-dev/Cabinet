# 작업 019: Global Graph load state production 연결
Status: Completed

## 목표와 범위
- [x] 전역 Graph page load가 공통 `GraphLoadState` 전이를 실제로 사용한다.
- [x] complete, snapshot restart, capacity와 failure가 명시적 terminal/non-terminal phase로 노출된다.
- [x] 기존 verified graph 보존과 화면 상태 계약을 유지한다.
- 제외: 삭제 command, Sigma interaction, UI 상태 문구 변경

## 선행 결과
- Task 012는 pure load state machine을 추가했지만 production controller는 이를 사용하지 않는다.
- Task 017은 bounded completion을 구현했고 Task 018은 1k p95 gate를 통과했다.

## 검증
- [x] RED: completion/restart/capacity/failure 결과의 `globalLoadState` assertion이 실패한다.
- [x] GREEN: controller가 pure transition 결과를 snapshot에 반영한다.
- [x] REFACTOR: page generation guard와 machine generation 책임을 섞지 않는다.
- [x] DOCS: Not required - 계획에 이미 상태 계약이 정의되어 있다.
- [x] REVIEW: incomplete를 Complete로 표시하지 않고 verified graph를 보존한다.

## 결과
- 변경: desktop global controller snapshot에 pure load state를 연결하고 page, restart, capacity, failure 전이를 실제 query 결과로 구동한다.
- 테스트: controller/load/performance 30/30 PASS, desktop asset build PASS, diff check PASS.
- 문서: Not required
- 위험/다음: 화면용 surface state와 절차용 load state를 의도적으로 분리했다. 다음은 누락된 document delete desktop mutation과 refresh cause를 연결한다.
