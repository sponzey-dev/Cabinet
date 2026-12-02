# 작업 052: scale 성능·memory 예산 계약 완성
Status: Completed

## 목표와 범위
- [x] query/layout/hover/pan/settings/resize 측정 누락과 예산 초과를 profile별로 거부한다.
- [x] 20회 이상 heap sample과 dispose 후 32MiB 이하 retained growth를 필수화한다.
- 제외: 실제 브라우저 측정 adapter와 current fingerprint report 생성.

## 검증
- [x] RED: 성능·memory 누락 report가 통과해 5개 중 1개 실패함을 확인했다.
- [x] GREEN: immutable profile 필드와 stable finding ID를 구현했다.
- [x] REFACTOR: 기존 bounded/integer helper로 고정 예산 검증을 정리하고 재검증했다.
- [x] DOCS: `.tasks/plan.md`에 고정된 측정 예산과 실제 evidence 잔여를 기록했다.
- [x] REVIEW: UI·I/O·설정 변경이 없고 report 자체 budget 입력이 없음을 확인했다.

## 결과
- 변경: query/layout/interaction/resize/heap 필수 field와 고정 budget을 추가했다.
- 테스트: scale/lifecycle/session 10/10, desktop asset build, diff check PASS.
- 문서: `.tasks/plan.md` GV-PERF와 Phase 9 최소 구현을 동기화했다.
- 위험/다음: 실제 clock/heap sample을 report profile로 조립하는 측정기가 남았다.
