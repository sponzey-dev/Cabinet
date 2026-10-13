# 작업 071: Graph native context menu 차단
Status: Completed

## 목표와 범위
- [x] Graph 우클릭에 Cabinet의 실행 가능한 node action만 표시한다.
- [x] WebView 기본 `Reload` 메뉴를 차단하되 custom context request는 보존한다.
- 제외: context action 추가, menu 디자인 변경.

## 검증
- [x] RED: topology host가 native context event의 default를 차단해야 한다는 계약 테스트를 추가하고 실패를 확인했다.
- [x] GREEN: 공통 topology surface 경계에서 default context menu만 최소 차단했다.
- [x] REFACTOR: host 접근성/interaction 테스트와 desktop 회귀를 통과시켰다.
- [x] DOCS: 기존 context 계약 복구이므로 task 결과만 기록한다.
- [x] REVIEW: release 앱의 문서 node 우클릭에서 `선택`·`열기`만 표시되고 WebView `Reload`가 사라짐을 확인했다.

## 결과
- 변경: topology host에서 native `contextmenu` default를 차단하고 Sigma custom context request를 보존했다.
- 테스트: RED 확인, focused 10/10, desktop 925/925, release package 실제 우클릭 PASS.
- 문서: Not required
- 위험/다음: task070 packaged input gate의 나머지 pointer/keyboard/drag 검증을 재개한다.
