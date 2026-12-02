# 작업 046: 순수 Graph 타임랩스 상태머신
Status: Completed

## 목표와 범위
- [x] authoritative 생성 시각과 identity tie-break로 결정적인 timeline plan을 만든다.
- [x] legacy/non-document unknown node는 시각을 추정하지 않고 baseline으로 유지한다.
- [x] Idle, Playing, Paused, Completed, Cancelled, Disposed 전이와 불변 visibility projection을 구현한다.
- 제외: React timer/control, Sigma hidden mapping, preference 저장과 packaged 검증.

## 기능 단위
- [x] Plan: known node를 `createdAtEpochMs`, identity 순으로 정렬하고 unknown node를 baseline으로 분리한다.
- [x] State: Play는 cursor 0에서 시작하고 Tick/Pause/Resume/Reset/Cancel/Dispose를 pure transition으로 처리한다.
- [x] Projection: baseline과 cursor까지의 node만 visible로 표시하고 edge는 양 끝 node가 visible일 때만 표시한다.

## 아키텍처와 정책
- [x] presentation controller는 Graph display DTO만 받고 domain, repository, clock, environment에 접근하지 않는다.
- [x] 입력 model과 생성 시각, relation, preference를 수정하지 않고 새 immutable result를 반환한다.
- [x] Reset/Cancel/Completed는 전체 graph를 복원하고 Disposed 이후 이벤트는 안정적인 오류 코드로 거부한다.
- [x] 상태 전이는 UI boolean 조합이나 timer handle을 포함하지 않는다.

## TDD와 검증
- [x] RED: controller module 부재로 정렬, 전이와 visibility 계약 테스트 실패를 확인했다.
- [x] GREEN: 테스트를 통과하는 최소 plan/state/projection 구현을 작성했다.
- [x] REFACTOR: 상태/event guard와 visibility 계산을 pure helper로 분리하고 인접 회귀를 재실행했다.
- [x] DOCS: 기존 PROJECT 생성 시각 authority를 유지하고 plan 구현 증거를 갱신했다.
- [x] REVIEW: 현재 시각/file mtime 추정, hidden I/O, document/relation mutation과 내부 ID 노출이 없음을 확인했다.

## 결과
- 변경: deterministic plan, pure timeline transition과 immutable visibility projection을 추가했다.
- 테스트: timeline/presenter/filter 9/9 PASS; desktop asset build와 diff check PASS.
- 문서: .tasks/plan.md 구현 증거를 동기화했고 PROJECT.md authority 계약을 재검증했다.
- 위험/다음: renderer에 visibility를 연결할 때 topology key를 제거해 layout을 재실행하지 않도록 해야 한다.
