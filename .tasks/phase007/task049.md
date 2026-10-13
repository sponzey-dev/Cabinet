# 작업 049: topology 규모 보고서 수명주기 계약
Status: Completed

## 목표와 범위
- [x] 1k/5k/10k 보고서가 20회 route 재진입과 resize 검증을 빠뜨리면 실패하게 한다.
- [x] 종료 후 timer, layout, renderer가 남거나 위치·카메라가 바뀌면 실패하게 한다.
- 제외: 실제 브라우저 프로파일 수집과 packaged macOS 수동 검증.

## 검증
- [x] RED: lifecycle 필드 누락 보고서가 통과해 4개 중 1개 실패함을 확인했다.
- [x] GREEN: immutable profile 계약과 stable finding ID의 최소 검증을 구현했다.
- [x] REFACTOR: 정수 하한·정확한 0 검증 helper로 정리하고 재검증했다.
- [x] DOCS: `.tasks/plan.md`에 계약 완료와 실제 수집 잔여 항목을 기록했다.
- [x] REVIEW: 민감 정보, 내부 ID, 설정·I/O 추가가 없고 diff check가 통과했다.

## 결과
- 변경: profile별 route/resize/blank/drift/disposal 불변식을 fail-closed 계약에 추가했다.
- 테스트: focused 4/4, 관련 lifecycle 20/20, desktop asset build PASS.
- 문서: `.tasks/plan.md` 현재 상태와 Phase 9 최소 구현을 동기화했다.
- 위험/다음: 실제 1k/5k/10k collector가 새 필드를 측정해 생성해야 한다.
