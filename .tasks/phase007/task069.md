# 작업 069: Graph 기본 camera 중심 좌표 복구
Status: Completed

## 목표와 범위
- [x] Global Graph가 reset, 창 resize와 route 재진입 뒤 Sigma의 중앙 camera에서 현재 node를 표시한다.
- [x] 사용자가 이동·확대한 v5/v6 camera는 보존하고 잘못된 v5 기본 원점만 이관한다.
- 제외: force layout 알고리즘 변경, Graph 필터 의미 변경, 새 UI.

## 검증
- [x] RED: 새 기본 camera가 `(0.5, 0.5)`이고 v5 기본 원점만 중앙으로 이관되는 계약 테스트를 작성해 실패를 확인했다.
- [x] GREEN: preference schema v6 기본값과 v5 camera migration만 최소 구현했다.
- [x] REFACTOR: preference 집중 11개와 desktop 전체 925개 회귀를 통과시켰다.
- [x] DOCS: 기존 Graph 사용자 계약 복구이므로 task 결과만 기록했다.
- [x] REVIEW: release 앱 restart, 1000x700↔1200x800 resize와 Home→Document→Graph 왕복에서 중앙 표시와 비동결을 확인했다.

## 결과
- 변경: Sigma 기본 camera를 중앙 좌표로 수정하고 schema v5의 잘못된 기본 원점만 v6 중앙값으로 이관했다.
- 테스트: RED 확인, 집중 11/11, desktop 전체 925/925, release restart/resize/route round-trip PASS.
- 문서: Not required
- 위험/다음: Phase 9의 pointer, keyboard, drag, context manual gate를 task070에서 최종 검증한다.
