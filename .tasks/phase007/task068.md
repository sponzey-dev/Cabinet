# 작업 068: Local Graph 설정 패널 경계 복구
Status: Completed

## 목표와 범위
- [x] Local Graph stage 안에서 설정 패널의 라벨, 그룹, 표시와 물리 제어를 모두 스크롤해 사용할 수 있게 한다.
- [x] Global Graph의 310px 패널 폭과 canvas 상호작용을 보존한다.
- 제외: 설정 의미 변경, Graph layout 변경, 새 디자인.

## 검증
- [x] RED: stage 경계, 명시적 높이, grid 정렬, 내부 스크롤과 overscroll 차단 계약을 추가하고 기존 CSS에서 실패를 확인했다.
- [x] GREEN: anchor/panel의 width, height, pointer-event와 overflow 경계만 최소 수정했다.
- [x] REFACTOR: 관련 66개 테스트와 desktop 전체 924개 회귀를 통과시켰다.
- [x] DOCS: 사용자 기능과 설정 의미가 바뀌지 않으므로 task 결과만 기록했다.
- [x] REVIEW: 실제 Local/Global 패널의 하단 제어, reset, canvas 확대와 좁은 창 resize를 검증했다.

## 결과
- 변경: 패널을 stage 내부의 고정 높이 scroll container로 만들고 바깥 사이드바로의 overscroll 전파를 차단했다.
- 테스트: RED 확인, 집중 66/66, desktop 전체 924/924, release 앱 Local/Global scroll·reset·zoom PASS.
- 문서: Not required
- 위험/다음: resize와 route 왕복 후 Global Graph node가 stage 밖으로 밀리는 별도 viewport 회귀를 task069에서 수정한다.
