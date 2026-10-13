# Task 041. Home Summary 공통 토폴로지 뷰어 전환

Status: Completed

## 목표와 범위

- [x] Home `내 지식 지도`가 전용 고정 좌표 SVG 대신 공통 topology presenter/model/host를 사용한다.
- [x] authoritative graph에서 최대 6개 노드와 내부 edge를 결정적으로 선택하고 문서만 열 수 있게 한다.
- [x] Summary와 Canvas가 capability에서 금지한 카메라·자동 배치 control을 노출하지 않는다.
- 제외: Global/Local 설정 panel 재구성, Canvas surface 교체, native graph query 변경.

## 아키텍처

- [x] 요약 선택은 React와 I/O에 의존하지 않는 pure presentation policy로 분리한다.
- [x] Home은 `presentGraphNodes -> summary policy -> createPreferredTopologyRendererModel -> ReactTopologyVisualHost` 방향만 사용한다.
- [x] 내부 identity는 callback key로만 전달하고 사용자 label이나 summary에 출력하지 않는다.
- [x] route 전환은 기존 `onOpenGraph`와 `onOpenDocument` callback 경계를 유지한다.

## 검증

- [x] RED: selector 부재, mode attribute 부재, control capability 부재를 3종 실패로 확인했다.
- [x] GREEN: pure selector, Home 공통 조립, capability-gated host로 집중 테스트 19/19를 통과했다.
- [x] REFACTOR: dead Home renderer/action/style을 제거하고 action 계약 34/34를 통과했다.
- [x] DOCS: `.tasks/plan.md`, `PROJECT.md`, `README.md`를 현재 동작으로 갱신했다.
- [x] REVIEW: 전체 desktop 874/874, bundle, diff check를 통과했고 설정·로그·외부 I/O 추가가 없다.

## 결과

- 변경: Home 전용 SVG를 공통 Summary viewer로 교체하고 mode별 control을 capability로 제한했다.
- 테스트: focused 19/19, action 계약 34/34, desktop 전체 874/874, asset build PASS.
- 문서: plan, PROJECT, README 동기화 완료.
- 위험/다음: Home startup 실측은 최종 macOS gate에서 검증하며 다음은 Canvas 공통 interaction subset과 viewer gate다.
