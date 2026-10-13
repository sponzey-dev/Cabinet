# Task 037. Bounded ForceAtlas2 Mapping
Status: Completed

## 목표와 범위
- [x] center, repel, link strength와 link distance 값을 검증 가능한 layout 설정으로 변환한다.
- [x] distance 증가가 link attraction을 약화해 목표 거리 의미를 보존하게 한다.
- 제외: layout engine 교체, UI slider 범위 변경, Canvas physics.

## 현재 근거
- [x] mode preference는 네 force 값을 bounded percentage로 저장한다.
- [x] current worker factory가 변환을 inline으로 수행해 adapter 없이 단위 검증할 수 없다.
- [x] link distance는 초기 seed scale에만 적용돼 settling 후 의미가 약하다.

## 기능 단위
- [x] pure mapper가 gravity, scaling, edge weight, slowdown과 seed distance를 반환한다.
- [x] link strength가 같을 때 distance 증가가 edge attraction을 결정적으로 낮춘다.
- [x] reduced motion, stale generation과 dispose 계약은 기존 adapter가 유지한다.

## TDD
- [x] RED: 네 slider의 default/min/max와 strength-distance 조합 테스트를 실패시킨다.
- [x] RED: invalid/누락 값이 safe default를 반환하는 테스트를 실패시킨다.
- [x] GREEN: worker factory와 initial position이 같은 mapper 결과를 사용한다.
- [x] REFACTOR: inline 산술과 magic default를 pure mapper로 이동한다.

## 아키텍처와 정책
- [x] mapper는 vendor-independent 입력을 받고 I/O와 worker 생성을 수행하지 않는다.
- [x] renderer/usecase/domain에 ForceAtlas2 type을 유출하지 않는다.
- [x] 설정은 immutable request로 전달하고 environment/global 조회를 추가하지 않는다.

## 검증
- [x] mapper와 layout adapter 회귀 테스트가 통과한다.
- [x] rapid force generation, reduced motion와 disposal 테스트가 유지된다.
- [x] desktop asset build와 `git diff --check`가 통과한다.

## 결과
- 변경: pure force mapper, strength/distance edge attraction과 seed scale 통합.
- 테스트: force/layout/settings 관련 28/28, desktop asset build 및 diff check PASS.
- 문서: PROJECT.md, README.md, AGENTS.md에 네 force 의미와 fail-closed 규칙을 동기화했다.
- 위험/다음: Phase 6 완료. 삭제 current/projection/refresh의 durable end-to-end gap을 Phase 7 선행 작업으로 넘긴다.
