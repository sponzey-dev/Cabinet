# 작업 025: 실행 가능한 node context menu
Status: Completed

## 목표와 범위
- [x] context request 위치에 keyboard/pointer 공통 menu를 표시한다.
- [x] 모든 node에 실제 selection action, navigable node에만 open action을 제공한다.
- [x] background, Escape와 action 실행 후 menu를 닫는다.
- 제외: 새 도메인 command, unresolved link 생성/삭제, asset 삭제

## 선행 결과
- Task 024는 pointer와 Shift+F10 context request를 같은 callback으로 전달한다.
- callback 소비 UI가 없어 현재 사용자는 context 결과를 볼 수 없다.

## 검증
- [x] RED: action presenter와 menu accessibility/source assertion이 실패한다.
- [x] GREEN: 실제 callback이 있는 action만 role=menu/menuitem으로 렌더링한다.
- [x] REFACTOR: menu state는 host-local transient state이며 graph/layout model에 넣지 않는다.
- [x] DOCS: Not required - Phase 3 context 계약 구현이다.
- [x] REVIEW: 내부 key를 visible label로 표시하지 않고 menu open이 layout/camera를 변경하지 않는다.

## 결과
- 변경: pointer/keyboard 공통 transient menu와 safe action presenter를 추가하고 select/open 실행 후 닫도록 연결했다.
- 테스트: context/accessibility 8/8 PASS, 관련 interaction 26/26 PASS, desktop asset build PASS.
- 문서: Not required
- 위험/다음: Phase 2 durable delete gap은 남아 있다. 다음은 Phase 4 preference 구현 증거를 평가한다.
