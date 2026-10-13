# Task 034. Group Color Renderer 연결
Status: Completed

## 목표와 범위
- [x] first-match group color token을 renderer node까지 손실 없이 전달한다.
- [x] Global/Local이 mode별 저장 group 설정을 같은 방식으로 적용한다.
- 제외: tag node 생성, group 편집 UX 변경, layout/position 변경.

## 현재 근거
- [x] Task 033의 pure group policy가 priority와 safe query를 결정한다.
- [x] renderer node color는 현재 kind/selected/center만 사용한다.
- [x] Global/Local은 각각 mode preference와 공통 renderer model을 사용한다.

## 기능 단위
- [x] display nodes에 group 결과를 적용하고 topology renderer model에 bounded token을 보존한다.
- [x] Sigma mapper가 token palette를 사용하되 selected/center/muted 강조 우선순위를 보존한다.
- [x] group 변경은 appearance update만 만들고 topology/layout 입력을 바꾸지 않는다.

## TDD
- [x] RED: group token과 selected/center/muted 우선순위 실패를 확인했다.
- [x] RED: mode preference 조립 함수 부재 실패를 확인했다.
- [x] GREEN: pure annotation, 공통 조립 함수와 vendor palette를 구현했다.
- [x] REFACTOR: Global/Local이 같은 preferred renderer model builder를 사용한다.

## 아키텍처와 정책
- [x] domain/usecase/native DTO에 presentation color를 추가하지 않았다.
- [x] renderer는 raw query를 파싱하지 않고 bounded color token만 받는다.
- [x] group 변경으로 layout generation, camera 또는 position을 바꾸지 않는다.

## 검증
- [x] group/renderer/orchestrator 집중 테스트 26/26이 통과했다.
- [x] Global/Local/settings/controller 회귀 91/91과 asset build가 통과했다.
- [x] `git diff --check`와 bounded palette 검토가 통과했다.

## 결과
- 변경: bounded group token, common renderer builder, Sigma palette wiring.
- 테스트: focused 26/26, surface 회귀 91/91, asset build PASS.
- 문서: `PROJECT.md`, `README.md` 동기화.
- 위험/다음: authoritative tags를 시각 tag node로 표시하는 toggle이 남았다.
