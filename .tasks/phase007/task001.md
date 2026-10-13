# 작업 001: 공통 노드 interaction과 capability 계약
Status: Completed

## 목표와 범위
- [x] hover/focus, press/move/release, activation, context, background event를 결정적인 command로 변환한다.
- [x] Global/Local/Summary와 Canvas의 selection·activation·control capability 차이를 검증한다.
- 제외: Sigma event wiring, React UI, renderer/layout 변경, preference 저장

## 검증
- [x] RED: hover/focus 동등성, click/drag 구분, navigation guard와 Canvas selection 테스트의 예상 실패 확인
- [x] GREEN: pure policy와 mode capability 최소 구현 후 집중 테스트 통과
- [x] REFACTOR: vendor/framework import가 없고 중복 transition이 없는지 정리 후 재검증
- [x] DOCS: Not required - 내부 계약만 추가하고 사용자 기능·실행 방법은 아직 변경하지 않음
- [x] REVIEW: 내부 key 비노출, 외부 I/O·환경 접근·전역 mutable state 부재 확인

## 결과
- 변경: `topology_viewer_contract.ts`에 surface capability를, `node_viewer_interaction_policy.ts`에 pure interaction state/transition을 추가했다.
- 테스트: 신규 테스트의 module-not-found RED를 확인했고 관련 renderer 회귀를 포함한 15개 테스트가 통과했다.
- 문서: Not required
- 위험/다음: 실제 Sigma/React wiring은 변경하지 않았다. 다음 작업에서 vendor-independent renderer event/command 경계를 정의한다.
