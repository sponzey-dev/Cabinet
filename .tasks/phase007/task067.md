# 작업 067: 실제 macOS Accessibility UX 승인
Status: Completed

## 목표와 범위
- [x] 실제 release `.app`의 Home, Global, Local Graph 상호작용을 macOS Accessibility API로 조작한다.
- [ ] 설정, resize, route 왕복과 앱 재시작 preference 복원을 실제 창에서 검증한다.
- 제외: 제품 코드 변경, 유예 플랫폼, 사용자 데이터 삭제.

## 검증
- [x] BASELINE: 패키지 창과 WebView accessibility tree가 실제 사용자 label을 노출하는지 확인한다.
- [x] INTERACTION: Home summary node activation과 Global/Local route 진입을 실제 UI에서 확인한다.
- [x] SETTINGS: Local depth, attachment filter와 group 추가를 조작해 설정 패널 clipping/overflow 실패를 재현한다.
- [ ] LIFECYCLE: resize와 route 왕복에서 창이 응답하고 Graph가 blank/freeze되지 않는지 확인한다.
- [ ] RESTART: global/local preference가 재시작 뒤 독립적으로 복원되는지 확인한다.
- [ ] DOCS: 실제 승인 결과를 task065, plan, PROJECT, README, ROADMAP에 동기화한다.
- [ ] REVIEW: 내부 ID·경로·원문 노출과 파괴적 action이 없었는지 확인한다.

## 결과
- 변경: 제품 코드는 변경하지 않고 실제 package UX gate의 첫 실패를 분리했다.
- 테스트: Home node activation과 Local 설정 조작 성공, 설정 패널 clipping/overflow 재현.
- 문서: task068 수정 작업으로 인계한다.
- 위험/다음: 설정 패널이 Local Graph stage 경계를 넘고 잘려 나머지 수동 gate를 진행할 수 없다.
