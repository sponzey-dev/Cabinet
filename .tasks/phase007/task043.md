# Task 043. Canvas context menu와 관계 emphasis

Status: Completed

## 목표와 범위

- [x] Canvas hover와 keyboard focus가 연결 카드/edge를 강조하고 비연결 항목을 약화한다.
- [x] 우클릭과 `Shift+F10`이 공통 context policy를 거쳐 실제 가능한 선택/열기 action만 표시한다.
- [x] emphasis/context 동작이 Canvas geometry, revision과 durable command를 변경하지 않는다.
- 제외: Canvas 저장 schema, topology force/layout, 카드 CRUD, Global/Local context menu 변경.

## 아키텍처

- [x] pure Canvas bridge가 hover/focus/leave/context event를 공통 interaction policy decision으로 변환한다.
- [x] DOM adapter는 decision의 emphasis/context command만 class/menu visibility로 반영한다.
- [x] edge source/target identity는 DOM matching key로만 사용하고 사용자 text와 로그에 출력하지 않는다.
- [x] context action은 공통 presenter를 사용하고 unavailable target의 open을 렌더링하지 않는다.

## 검증

- [x] RED: emphasis/context export, DOM adapter, marker/menu와 style 부재를 실패로 확인했다.
- [x] GREEN: decision adapter, DOM emphasis와 accessible menu로 focused 49/49를 통과했다.
- [x] REFACTOR: context action도 기존 Canvas intent runner로 selection/open을 실행한다.
- [x] DOCS: plan, PROJECT, README의 Canvas interaction 계약을 갱신했다.
- [x] REVIEW: focused 49/49, desktop 881/881, bundle과 diff check를 통과시켰다.

## 결과

- 변경: Canvas 관계 emphasis와 accessible context menu를 공통 policy에 연결했다.
- 테스트: focused 49/49, desktop 전체 881/881 PASS.
- 문서: plan, PROJECT, README 동기화 완료.
- 위험/다음: 실제 WebView pointer 위치와 focus 복귀는 최종 macOS packaged gate에서 재검증한다.
