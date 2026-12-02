# Task 006. Milkdown Adapter Cabinet Syntax Composition

## 1. Task Purpose

- [x] 이 태스크의 목적은 `createMilkdownDocumentSurfaceAdapter`가 Cabinet syntax presentation과 action bridge를 명시적 dependency로 받을 수 있게 만드는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 `Phase 4. Cabinet Syntax Plugins for Milkdown`과 `Phase 5. Desktop React Surface Integration` 사이의 composition boundary에 기여한다.
- [x] 완료 후 Milkdown adapter는 hidden config나 runtime provider switch 없이 wikilink/asset/fallback plugin contract를 사용할 준비 상태가 된다.

## 2. Current Context

- [x] Task 004에서 Cabinet syntax presentation contract를 추가했다.
- [x] Task 005에서 plugin skeleton과 action bridge contract를 추가했다.
- [x] `createMilkdownDocumentSurfaceAdapter`는 body/revision/readOnly/onMarkdownChange만 받았고, 이 태스크에서 Cabinet syntax dependencies를 명시 option으로 받게 했다.
- [x] 이번 태스크는 실제 React UI 교체 전에 adapter construction boundary를 고정한다.

## 3. Scope

### Included

- [x] Milkdown adapter options에 Cabinet syntax dependency를 추가한다.
- [x] Adapter가 현재 body 기준 Cabinet syntax presentation snapshot을 제공한다.
- [x] Adapter가 Cabinet syntax action request를 action bridge로 위임한다.

### Excluded

- [x] 실제 Milkdown DOM mount 또는 React UI 교체를 하지 않는다.
- [x] ProseMirror schema/node view 구현을 하지 않는다.
- [x] Tauri command, filesystem, DB, network, environment 접근을 추가하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: adapter 생성 시 Cabinet syntax dependency를 명시적으로 주입한다.
- [x] 입력: source body, resolver callbacks, action callbacks.
- [x] 출력: adapter가 보유한 immutable dependency contract.
- [x] 성공 조건: env/config/global lookup 없이 options에서만 dependency를 받는다.
- [x] 실패 조건: adapter 내부에서 resolver/action bridge를 전역 또는 runtime switch로 조회한다.

### Functional Unit 2

- [x] 구현할 기능: adapter가 currentBody 기준 Cabinet syntax presentation을 반환한다.
- [x] 입력: adapter current body.
- [x] 출력: tokens/fallbacks snapshot.
- [x] 성공 조건: applyMarkdownBody 후 presentation도 새 body 기준으로 갱신된다.
- [x] 실패 조건: old body의 wikilink/asset token이 남아 UI action이 stale source range를 사용한다.

### Functional Unit 3

- [x] 구현할 기능: adapter가 Cabinet syntax action을 bridge에 위임한다.
- [x] 입력: `OpenLinkedDocument`, `OpenAssetPreview`, `OpenSourceEditor`.
- [x] 출력: action result.
- [x] 성공 조건: callback spy가 호출되고 adapter는 직접 route/Tauri/FS를 호출하지 않는다.
- [x] 실패 조건: mismatched token이 silent success로 처리된다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop Milkdown adapter와 tests다.
- [x] 도메인/usecase/인프라 계층은 변경하지 않는다.
- [x] 의존성 방향은 adapter -> syntax contract/action bridge로 유지한다.
- [x] 외부 시스템 접근은 추가하지 않는다.
- [x] resolver/action callback은 composition root에서 주입할 수 있는 형태로 정의한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 피한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] Cabinet syntax enablement switch를 만들지 않는다.
- [x] resolver/action callbacks는 adapter options로 명시적으로 전달한다.
- [x] 프로세스 중간에 설정 값을 삽입하거나 변경하지 않는다.
- [x] 런타임 중간 editor provider 변경을 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] adapter lifecycle state machine은 기존 `transitionMilkdownAdapterLifecycle`를 유지한다.
- [x] Cabinet syntax action result는 `Handled`, `Rejected`, `FallbackRequired`로 유지한다.
- [x] stale body update는 기존 `applyMarkdownBody` revision guard 범위에서 다룬다.
- [x] 새 제품 상태머신을 추가하지 않는다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] 정상 케이스 테스트: adapter presentation snapshot, body update 후 snapshot 갱신, action bridge 위임.
- [x] 실패 케이스 테스트: mismatched action/token reject.
- [x] 경계값 테스트: source scan으로 hidden config, logging, Tauri/FS 접근 금지 확인.
- [x] 외부 의존성은 callback spy로 대체한다.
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
- [x] 기존 lifecycle state machine을 유지한다.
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

- [x] 수행한 변경 사항: Milkdown adapter options에 `cabinetSyntax` dependency를 추가하고, current body 기반 presentation getter와 action bridge 위임 메서드를 구현했다.
- [x] 생성하거나 수정한 파일: `apps/desktop/src/milkdown_document_surface.ts`, `apps/desktop/tests/desktop_milkdown_adapter_cabinet_composition_tests.ts`, `.tasks/task006.md`.
- [x] 실행한 테스트 명령과 결과: task006 단위 테스트 4개 통과, 관련 회귀 묶음 88개 통과.
- [x] 검증한 항목: explicit dependency injection, body update 후 syntax snapshot 갱신, action bridge 위임, hidden config/log/I/O 금지.
- [x] 남은 위험 요소: 아직 실제 React workbench가 Milkdown adapter를 mount하지 않고, 실제 Milkdown DOM editor도 생성하지 않는다.
- [x] 후속 태스크에서 이어받아야 할 내용: React authoring surface에 Milkdown host boundary를 추가하고 기존 WYSIWYG를 대체할 수 있는 mount point를 만든다.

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
- [ ] 실제 Milkdown DOM mount API 구현 전 사용자 결정이 필요한 editor UX 선택지가 발생했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
