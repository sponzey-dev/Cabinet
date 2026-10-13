# Task 026. Graph preference v3 mode 분리 계약

## Goal
- [x] Global/Local Graph 설정이 서로 덮어쓰지 않는 version 3 preference 계약을 만든다.
- [x] v1/v2 설정을 의미 손실 없이 두 mode에 migration한다.
- [x] 비정상 수치, 중복 group 우선순위, 허용되지 않은 color token을 전체 기본값으로 거부한다.

## Context
- [x] Phase 3 공통 pointer/keyboard/context interaction은 검증됐다.
- [x] 현재 schema v2는 filter와 camera를 한 벌만 저장해 global/local state를 분리하지 못한다.
- [x] Phase 4는 Filters, Groups, Display, Forces와 mode별 persistence를 요구한다.

## Scope
- [x] `desktop_graph_preference.ts`에 v3 DTO, parser, migration, mode helper를 추가한다.
- [x] composition root가 현재 Graph scope에 맞는 mode만 읽고 갱신하게 한다.
- [x] preference/controller 테스트로 fail-closed와 mode isolation을 검증한다.
- [x] Native DTO/persistence migration과 settings panel UI는 다음 태스크로 넘긴다.

## TDD
- [x] RED: 신규 export 부재와 v2 구조 때문에 2개 테스트가 실패함을 확인했다.
- [x] GREEN: parser/helper/root 변경으로 10개 관련 테스트를 통과시켰다.
- [x] REFACTOR: mode 검증과 immutable clone을 `parseMode`에 집중했다.

## Architecture And Policy
- [x] preference는 presentation 경계의 불변 값이며 Domain/UseCase에 UI 설정 타입을 유출하지 않는다.
- [x] 외부 설정이나 환경 변수는 추가하지 않는다.
- [x] 저장 실패 시 검증된 session preference를 보존한다.
- [x] Product Log가 필요한 사용자 영향 이벤트는 없으며 Development Log도 추가하지 않는다.
- [x] 단순 parse/update이므로 별도 상태머신을 추가하지 않는다.

## Validation
- [x] preference/controller/wiring/scheduler 테스트 10/10이 통과했다.
- [x] desktop asset build가 통과했다.
- [x] global 변경이 local preference를 변경하지 않는다.
- [x] v1/v2 migration과 invalid v3 fail-closed가 결정적이다.

## Completion
- [x] 변경: preference v3 계약, mode helper, mode별 camera scheduler와 root wiring.
- [x] 검증: 관련 Node 테스트 10/10 PASS, desktop asset build PASS.
- [x] 다음: native persistence v3 migration을 최우선 작업으로 결정했다.
