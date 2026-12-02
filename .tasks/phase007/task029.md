# Task 029. Display와 Forces renderer 적용

## Goal
- [x] Display 설정이 node/link presentation에 즉시 반영되고 layout을 재시작하지 않는다.
- [x] Forces 설정은 debounce/coalesce된 최신 generation layout 하나만 요청한다.
- [x] Global/Local renderer가 같은 변환 규칙과 범위를 사용한다.

## Context
- [x] Task 028에서 공통 settings overlay와 persistence callback이 연결됐다.
- [x] v3 display/forces 값은 아직 renderer model과 layout request에 사용되지 않는다.
- [x] appearance와 force 변경의 side effect를 분리해야 위치 튐을 방지할 수 있다.

## Scope
- [x] pure display/force projection policy를 추가한다.
- [x] visual host/orchestrator가 display update와 force layout update를 구분한다.
- [x] Global/Local callsite에 현재 mode preference를 주입한다.
- [x] Group matching과 authoritative filter metadata는 Phase 5로 넘긴다.

## TDD
- [x] RED: appearance mapping과 `applyForces` 부재로 3개 테스트 실패를 확인했다.
- [x] GREEN: preference policy, adapter mapping과 force scheduler를 구현했다.
- [x] REFACTOR: Global/Local 변환을 `applyTopologyVisualPreference`로 통합했다.

## Architecture And Policy
- [x] renderer library option은 presentation adapter 밖으로 누출하지 않는다.
- [x] force slider 변경은 transient UI state이며 환경 설정을 재조회하지 않는다.
- [x] layout generation은 stale completion을 무시한다.
- [x] 로그 추가 없이 기존 Development 측정 경계로 검증한다.

## Validation
- [x] visual policy/orchestrator/adapter 테스트 25/25가 통과했다.
- [x] settings/surface/accessibility 회귀 테스트 94/94가 통과했다.
- [x] desktop asset build가 통과했다.

## Completion
- [x] 변경: vendor-neutral appearance/forces, Sigma mapping, FA2 policy, coalescer.
- [x] 검증: visual 25/25, UI/accessibility 94/94, asset build PASS.
- [x] Phase 4 완료; Phase 5 authoritative filter data gap을 다음 작업으로 평가한다.
