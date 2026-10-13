# Task 028. 공통 Graph settings overlay

## Goal
- [x] Global/Local이 같은 접근 가능한 settings panel을 사용한다.
- [x] 패널은 Filters, Groups, Display, Forces 순서와 mode별 기본값 복원을 제공한다.
- [x] 패널 open/close와 appearance 변경은 layout request나 Graph stage resize를 만들지 않는다.

## Context
- [x] Task 026~027에서 v3 mode preference와 durable persistence가 검증됐다.
- [x] 현재 Graph filter chip은 surface별로 흩어져 있고 Groups/Display/Forces UI가 없다.
- [x] Local depth는 mode-specific control로 유지해야 한다.

## Scope
- [x] pure panel command/update policy와 React overlay component를 추가한다.
- [x] 모든 control의 label/current value/keyboard operation을 검증한다.
- [x] Global Graph와 Local document Graph에 같은 component를 연결한다.
- [x] Force layout 실제 적용과 authoritative group query는 후속 태스크로 넘긴다.

## TDD
- [x] RED: settings module 부재와 overlay CSS 부재를 확인했다.
- [x] GREEN: pure update/reset, common component와 root callback을 구현했다.
- [x] REFACTOR: checkbox/range control 생성을 공통 helper로 정리했다.

## Architecture And Policy
- [x] component는 persistence/I/O를 직접 수행하지 않고 validated callback만 발생시킨다.
- [x] panel은 absolute overlay이며 Graph stage geometry를 변경하지 않는다.
- [x] 설정은 환경 변수가 아니라 immutable preference DTO로 전달한다.
- [x] 단순 UI command이므로 별도 상태머신과 Product Log를 추가하지 않는다.

## Validation
- [x] settings panel/policy와 preference 테스트 11/11이 통과했다.
- [x] Graph/authoring surface 회귀 테스트 80/80이 통과했다.
- [x] desktop asset build가 통과했다.

## Completion
- [x] 변경: common settings overlay, mode update/reset, root persistence callback.
- [x] 검증: policy 11/11, UI regression 80/80, asset build PASS.
- [x] 다음: renderer/layout setting 적용을 다음 작업으로 결정했다.
