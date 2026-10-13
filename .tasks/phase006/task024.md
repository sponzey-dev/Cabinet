# 작업 024: Desktop Composition Root와 실제 문서 후보 연결
Status: Completed

## 목표
- [x] 실제 macOS desktop authoring workbench가 indexed document suggestion provider를 사용하도록 composition root부터 Crepe adapter까지 명시적으로 연결한다.

## 현재 근거
- [x] 작업 022의 provider는 기존 navigator projection command만 사용한다.
- [x] 작업 023의 Crepe plugin은 provider가 주입될 때만 생성되며 저장 계층을 직접 알지 않는다.
- [x] 현재 workbench는 문서별 stable editor adapter를 캐시하므로 provider 변경 여부도 adapter 재사용 계약에 포함해야 한다.

## 범위
- [x] bootstrap에서 실제 desktop client 기반 provider를 한 번 생성한다.
- [x] authoring workbench option과 stable adapter factory를 통해 provider를 명시적으로 전달한다.
- [x] workspace/document identity가 있을 때만 suggestion option을 구성하고 테스트·fallback 화면에서는 비활성으로 유지한다.
- 제외: create/rename/delete 중 열린 popup 강제 refresh, durable save/reopen/Graph 검증

## TDD 및 구현 순서
- [x] RED: composition root/provider 전달, stable adapter 재사용, route-local model 비사용 source contract 테스트를 먼저 작성한다.
- [x] GREEN: 최소 option 전달과 provider identity-aware adapter cache를 구현한다.
- [x] REFACTOR: bootstrap 조립과 React presentation 옵션을 분리한다.
- [x] REVIEW: provider가 render마다 생성되지 않고 editor가 body 변경마다 remount되지 않음을 확인한다.

## 완료 기준
- [x] 실제 desktop client가 있으면 동일 provider instance가 현재 workspace/document의 Crepe adapter에 전달된다.
- [x] provider가 없거나 document identity가 없으면 기존 editor가 그대로 동작한다.
- [x] navigatorModel, recent documents 또는 현재 route search 결과를 후보 원본으로 전달하지 않는다.
- [x] body/revision/asset preview 변경은 기존 stable adapter를 재사용한다.
- [x] 관련 React/Crepe tests와 desktop asset build가 통과한다.

## 결과
- 변경: `desktop_entry`가 indexed provider를 bootstrap에서 한 번 생성하고 workbench가 provider identity를 stable Crepe adapter 재사용 계약과 현재 workspace/document option에 포함한다.
- 테스트: workbench 계약 2개, provider/Crepe 집중 테스트 19개 및 desktop asset build가 통과했다.
- 검증: 외부 I/O는 provider 경계에 남고 popup/plugin에는 route-local 후보 배열, 환경 조회, 디버그 로그가 추가되지 않았다. `git diff --check`도 통과했다.
- 위험: mutation freshness와 durable link round-trip은 후속 태스크에서 검증한다.
- 다음: 실제 Crepe 입력/선택/Markdown export를 통합 검증한다.
