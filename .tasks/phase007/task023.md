# 작업 023: Sigma drag threshold와 accidental click 억제
Status: Completed

## 목표와 범위
- [x] viewport 이동량 6px 미만은 click 후보로 유지한다.
- [x] threshold 이상에서만 node drag를 시작하고 position을 갱신한다.
- [x] drag 완료 직후 같은 node의 click을 한 번 억제하고 start/complete event를 방출한다.
- 제외: position 영속 저장, keyboard pan/zoom, Canvas geometry adapter

## 선행 결과
- Task 022는 single-click 의미를 mode별로 고정했다.
- 현재 Sigma runtime은 1px 이동도 drag로 처리하며 click 억제 계약이 없다.

## 검증
- [x] RED: threshold boundary와 drag event bridge assertion이 실패한다.
- [x] GREEN: one gesture owner가 click/drag를 배타적으로 완료한다.
- [x] REFACTOR: threshold 계산을 pure helper로 분리하고 vendor graph position은 경계 안에 둔다.
- [x] DOCS: Not required - Phase 3 drag 계약 구현이다.
- [x] REVIEW: drag가 activation을 만들지 않고 camera가 종료 시 다시 활성화된다.

## 결과
- 변경: Sigma runtime에 6px threshold, exclusive drag completion, next-click suppression과 공통 drag event bridge를 추가했다.
- 테스트: interaction/Sigma/orchestrator 23/23 PASS, desktop asset build PASS.
- 문서: Not required
- 위험/다음: keyboard pan/zoom/context/clear가 아직 visual host에 연결되지 않았다.
