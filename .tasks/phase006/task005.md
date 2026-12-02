# Task 005. Cabinet Syntax Plugin Skeleton and Action Bridge

## 1. Task Purpose

- [x] 이 태스크의 목적은 Task 004의 Cabinet syntax token을 Milkdown plugin skeleton 파일 경계와 UI action bridge로 연결하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 `Phase 4. Cabinet Syntax Plugins for Milkdown` 중 wikilink plugin, asset plugin, fallback plugin, link/asset/source edit action bridge에 기여한다.
- [x] 완료 후 프로젝트는 실제 ProseMirror node 구현 전에도 open linked document, open asset preview, edit from source 액션을 내부 ID 노출 없이 테스트 가능한 계약으로 가진다.

## 2. Current Context

- [x] Task 003에서 Milkdown CommonMark/GFM round-trip gate를 추가했다.
- [x] Task 004에서 Cabinet wikilink/asset/fallback presentation contract를 추가했다.
- [x] `.tasks/plan.md`가 요구한 `milkdown_cabinet_wikilink_plugin.ts`, `milkdown_cabinet_asset_plugin.ts`, `milkdown_cabinet_fallback_plugin.ts` 파일 경계가 없었고 이 태스크에서 추가했다.
- [x] 이번 태스크는 실제 Milkdown mount 전에 plugin action boundary를 먼저 고정해야 한다.

## 3. Scope

### Included

- [x] Wikilink plugin skeleton contract 파일을 추가한다.
- [x] Asset reference plugin skeleton contract 파일을 추가한다.
- [x] Source fallback plugin skeleton과 action bridge를 추가한다.

### Excluded

- [x] 실제 Milkdown/ProseMirror schema, node view, mark view 구현은 하지 않는다.
- [x] Tauri command, filesystem, DB, network, environment 접근을 추가하지 않는다.
- [x] 제품 기본 편집 surface를 Milkdown으로 교체하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: wikilink/asset/fallback plugin skeleton이 token kind와 supported action을 명시한다.
- [x] 입력: Task 004의 syntax token 또는 fallback token.
- [x] 출력: plugin name, token kind, supported action list.
- [x] 성공 조건: plugin skeleton이 Milkdown runtime 없이 import 가능하다.
- [x] 실패 조건: plugin skeleton이 Tauri, DB, network, env 또는 Product Log를 직접 호출한다.

### Functional Unit 2

- [x] 구현할 기능: action bridge가 chip action을 명시적 callback으로 전달한다.
- [x] 입력: `OpenLinkedDocument`, `OpenAssetPreview`, `OpenSourceEditor` action.
- [x] 출력: callback invocation 또는 stable failure code.
- [x] 성공 조건: wikilink target과 asset ID는 callback 인자로만 전달되고 user-facing label에는 노출되지 않는다.
- [x] 실패 조건: bridge가 route 변경, Tauri command, filesystem 조회를 직접 수행한다.

### Functional Unit 3

- [x] 구현할 기능: invalid/stale token action을 저장 불가 또는 fallback action으로 분류한다.
- [x] 입력: missing range, mismatched token kind, unknown action.
- [x] 출력: `Rejected` result with stable error code.
- [x] 성공 조건: 불확실한 source range는 source editor fallback으로만 이어진다.
- [x] 실패 조건: 불확실한 token이 silent no-op 또는 성공으로 처리된다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop presentation adapter contract와 tests다.
- [x] 도메인/usecase/인프라 계층은 변경하지 않는다.
- [x] 의존성 방향은 desktop adapter -> editor parser/presentation contract로 유지한다.
- [x] plugin skeleton은 Milkdown runtime type을 직접 import하지 않는다.
- [x] 실제 open 동작은 callbacks를 통해 desktop controller가 소유한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 피한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] plugin enablement switch를 만들지 않는다.
- [x] callback은 생성자 인자로 명시적으로 전달한다.
- [x] 프로세스 중간에 설정 값을 삽입하거나 변경하지 않는다.
- [x] 런타임 중간 provider 변경을 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 제품 상태머신은 필요하지 않다.
- [x] action result state는 `Handled`, `Rejected`, `FallbackRequired`로 명시한다.
- [x] 실패 상태는 stable error code로 표현한다.
- [x] 상태 전이는 순수 함수 또는 callback 결과로 테스트 가능하게 만든다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] 정상 케이스 테스트: wikilink open, asset open, source fallback open.
- [x] 실패 케이스 테스트: mismatched action/token, missing source range.
- [x] 경계값 테스트: user-facing markup에 내부 ID/file path가 없는지 확인한다.
- [x] 외부 의존성은 callback spy로 대체한다.
- [x] 설정 값 전달 방식 테스트를 source scan으로 검증한다.
- [x] 로그 정책 검증 테스트를 source scan으로 검증한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 로그를 추가하지 않는다.
- [x] action state를 명시적으로 구현한다.
- [x] 중복과 구조 문제를 정리한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항: Cabinet wikilink/asset/fallback plugin skeleton contract와 action bridge를 추가했다.
- [x] 생성하거나 수정한 파일: `apps/desktop/src/milkdown_cabinet_wikilink_plugin.ts`, `apps/desktop/src/milkdown_cabinet_asset_plugin.ts`, `apps/desktop/src/milkdown_cabinet_fallback_plugin.ts`, `apps/desktop/src/milkdown_cabinet_action_bridge.ts`, `apps/desktop/src/milkdown_cabinet_syntax_contract.ts`, `apps/desktop/tests/desktop_milkdown_cabinet_plugin_bridge_tests.ts`, `.tasks/task005.md`.
- [x] 실행한 테스트 명령과 결과: task005 단위 테스트 4개 통과, 관련 회귀 묶음 84개 통과.
- [x] 검증한 항목: action callback bridge, mismatched token rejection, no hidden I/O/env/logging, no Milkdown runtime import in skeleton files.
- [x] 남은 위험 요소: 실제 Milkdown adapter construction이 아직 이 skeleton과 syntax contract를 받지 않는다.
- [x] 후속 태스크에서 이어받아야 할 내용: `createMilkdownDocumentSurfaceAdapter` option에 Cabinet syntax/action dependencies를 명시적으로 추가한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [ ] 다음 태스크를 `taskXXX.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 실제 Milkdown/ProseMirror plugin API 선택이 필요해져 사용자 결정 없이 안전하게 진행할 수 없다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
