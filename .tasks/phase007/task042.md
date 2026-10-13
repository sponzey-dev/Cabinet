# Task 042. Canvas interaction bridge와 viewer 등록 gate

Status: Completed

## 목표와 범위

- [x] Canvas click/keyboard selection과 명시적 open이 공통 `NodeViewerInteractionPolicy`의 Canvas capability를 거친다.
- [x] Canvas drag/resize는 기존 durable geometry callback만 사용하고 topology pin/layout command를 사용하지 않는다.
- [x] Global, Local, Home Summary, Canvas가 중앙 viewer registry에 mode와 rendering strategy를 선언한다.
- 제외: Canvas geometry/저장 schema, context menu UI, Global/Local panel 재구성.

## 아키텍처

- [x] Canvas adapter는 node kind/availability를 pure node capability로 변환하고 policy decision만 callback으로 번역한다.
- [x] Canvas single click과 Enter/Space는 selection이며 document/asset button과 double click만 explicit activation이다.
- [x] registry는 shared host와 authored geometry를 구분하고 mode capability 모순을 fail closed로 거부한다.
- [x] 내부 node/target identity는 callback과 DOM interaction key로만 쓰고 사용자 text에 표시하지 않는다.

## 검증

- [x] RED: bridge/registry module 부재와 Canvas mode marker 부재를 실패로 확인했다.
- [x] GREEN: pure bridge, registry와 네 surface 조립을 구현해 집중 테스트 91/91을 통과했다.
- [x] REFACTOR: direct Canvas selection/open 분기를 bridge decision 번역으로 정리했다.
- [x] DOCS: `.tasks/plan.md`에 Canvas subset과 all-viewer gate의 구현 증거를 기록했다.
- [x] REVIEW: focused 91/91, desktop 878/878, bundle과 diff check를 통과시켰다.

## 결과

- 변경: Canvas policy bridge와 네 viewer의 mode/rendering registry를 연결했다.
- 테스트: focused 91/91, desktop 전체 878/878, asset build PASS.
- 문서: plan 동기화 완료.
- 위험/다음: Canvas context menu와 관계 emphasis가 아직 공통 사용자 경험에 연결되지 않아 후속 task에서 다룬다.
