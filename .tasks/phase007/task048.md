# 작업 048: React Timeline Control과 Lifecycle
Status: Completed

## 목표와 범위
- [x] Global/Local 공통 host에 재생, 일시정지/재개, 초기화 control과 진행 상태를 제공한다.
- [x] one-shot tick scheduler와 reduced-motion 즉시 완료 경로를 연결하고 unmount에서 timer를 해제한다.
- [x] timeline에 보이는 node/edge만 semantic list와 접근성 summary에 포함한다.
- 제외: timeline preference 영속, 속도 설정, packaged macOS 수동 검증.

## 기능 단위
- [x] Scheduler: pending tick 교체, cancel, dispose를 주입 가능한 timer port로 구현한다.
- [x] Host: pure state transition과 hidden renderer projection으로 control action을 연결한다.
- [x] Accessibility: visible semantic node/edge count, aria-live 진행 상태와 summary/canvas control 비노출을 보장한다.

## 아키텍처와 정책
- [x] React는 timer lifecycle만 소유하고 생성 순서와 전이는 pure controller에 위임한다.
- [x] reduced-motion에서는 animation frame을 반복하지 않고 즉시 Completed/full graph로 전이한다.
- [x] route unmount, plan 변경, pause/reset/cancel에서 pending timer를 반드시 취소한다.
- [x] user-facing text에 node identity, timestamp와 내부 cursor를 노출하지 않는다.

## TDD와 검증
- [x] RED: scheduler module, timeline action/status와 reduced-motion finish 전이 부재를 확인했다.
- [x] GREEN: 최소 scheduler/host/CSS/action manifest 변경으로 집중 테스트를 통과시켰다.
- [x] REFACTOR: plan key memoization으로 동일 graph 재렌더에서 timer가 굶지 않게 하고 회귀를 재실행했다.
- [x] DOCS: PROJECT/README에 공통 Global/Local 시간순 보기 동작과 legacy baseline을 동기화했다.
- [x] REVIEW: timer leak, relayout, hidden semantic action, reduced-motion 반복 animation과 내부 값 노출이 없음을 확인했다.

## 결과
- 변경: one-shot scheduler, 공통 timeline controls, visible semantic projection과 reduced-motion finish를 연결했다.
- 테스트: timeline/Graph/React/CSS/action 회귀 117/117 PASS; desktop asset build와 diff check PASS.
- 문서: PROJECT.md, README.md와 .tasks/plan.md를 동기화했다.
- 위험/다음: 실제 packaged UI에서 재생 중 resize/route transition과 시각적 위치 안정성을 검증해야 한다.
