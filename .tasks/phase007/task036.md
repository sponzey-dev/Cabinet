# Task 036. Zoom-aware Label Fade Semantics
Status: Completed

## 목표와 범위
- [x] `라벨 흐림` 설정과 camera zoom이 실제 label visibility를 결정하게 한다.
- [x] 강조, 선택, 중심과 pin label은 일반 fade와 무관하게 계속 표시한다.
- 제외: label font/theme 변경, edge label, Graph topology와 layout force 변경.

## 현재 근거
- [x] appearance update는 layout을 재시작하지 않고 Sigma model에 전달된다.
- [x] 현재 mapper는 `labelFadePercent <= 50`만 보고 zoom을 사용하지 않는다.
- [x] renderer camera change는 orchestrator와 React host에 이미 전달된다.

## 기능 단위
- [x] pure bounded policy가 zoom, fade와 node emphasis로 label 표시 여부를 계산한다.
- [x] camera zoom 변경은 graph topology/layout generation 없이 label presentation만 갱신한다.
- [x] Global/Local이 같은 policy와 50~200% camera bound를 사용한다.

## TDD
- [x] RED: zoom/fade 경계와 selected/center/neighbor/pinned 예외 테스트를 먼저 실패시킨다.
- [x] RED: camera-only change가 layout request를 만들지 않는 테스트를 실패시킨다.
- [x] GREEN: vendor-neutral camera-aware model/update 경계를 최소 구현한다.
- [x] REFACTOR: Sigma와 host가 같은 pure policy를 사용하고 중복 threshold를 제거한다.

## 아키텍처와 정책
- [x] policy는 presentation-only pure function이며 Sigma/React/환경에 의존하지 않는다.
- [x] camera 값은 명시적 event/state로 전달하고 전역 조회를 추가하지 않는다.
- [x] 내부 ID, title 원문과 camera 상세를 Product Log에 남기지 않는다.

## 검증
- [x] policy, Sigma, orchestrator와 Global/Local surface 테스트가 통과한다.
- [x] appearance/camera 변경이 위치와 layout generation을 보존한다.
- [x] desktop asset build와 `git diff --check`가 통과한다.

## 결과
- 변경: bounded fade-to-size threshold와 Sigma mount/update 적용, 강조/pin 강제 라벨 보존.
- 테스트: 관련 TS 111/111, desktop asset build 및 diff check PASS.
- 문서: PROJECT.md, README.md, AGENTS.md에 zoom-aware label 의미를 동기화했다.
- 위험/다음: ForceAtlas2 네 설정의 변환 의미를 pure mapper와 테스트로 고정해야 한다.
