# Task 049. 현재 화면 액션 manifest 양방향 수렴

## 1. Task Purpose
- [x] 현재 React 화면의 literal/dynamic/conditional action이 모두 명시적 contract를 갖게 한다.
- [x] connected contract가 현재 화면 소스에서 사라졌는데도 manifest에 남는 역방향 stale 문제를 검출한다.
- [x] backup catalog와 attachment operation action이 실제 callback, boundary와 durability 의미로 분류되게 한다.

## 2. Current Context
- [x] Task 048 이후 current-source action audit를 실행해 literal backup action 4개와 attachment conditional expression 3개 미분류를 재현했다.
- [x] 현재 audit는 화면 action이 contract에 있는지는 검사하지만 connected contract가 현재 source에 존재하는지는 전체적으로 검사하지 않는다.
- [x] 기존 manifest/test 구조를 확장할 수 있으므로 새 script나 외부 설정은 필요 없다.

## 3. Scope
### Included
- [x] backup catalog select/retry/load-more와 restore preview retry contract를 추가한다.
- [x] document/workspace attachment cancel/repair/restart conditional family를 분류한다.
- [x] connected contract 대 source action 역방향 coverage audit를 추가한다.
### Excluded
- [x] UI callback 구현이나 native command 동작을 변경하지 않는다.
- [x] hidden out-of-scope action을 visible contract로 바꾸지 않는다.
- [x] package journey 기능을 확장하지 않는다.

## 4. Functional Units
### Functional Unit 1. Backup action contracts
- [x] selection은 view state, catalog retry/load-more는 query, preview retry는 command/readback으로 분류한다.
- [x] 각 contract는 existing interaction test와 package test를 참조한다.
### Functional Unit 2. Attachment conditional families
- [x] cancel expression은 document/workspace cancel action 두 개로 제한한다.
- [x] repair와 restart expression도 실제 두 scope action만 허용한다.
- [x] 새 action expansion이 family에 없으면 audit를 실패시킨다.
### Functional Unit 3. Reverse coverage
- [x] literal action과 dynamic/conditional family expansion을 observed source set으로 합친다.
- [x] connected contract가 observed set에 없으면 stable stale issue를 반환한다.
- [x] hidden out-of-scope contract는 source에 없어야 하며 reverse missing으로 계산하지 않는다.

## 5. Architecture Notes
- [x] source parsing과 audit는 test/release 경계에 유지한다.
- [x] React, controller와 native command 코드를 audit에 import하지 않는다.
- [x] contract는 boundary와 durability 의미만 표현하고 domain rule을 포함하지 않는다.

## 6. Configuration Rules
- [x] 환경 변수, 설정 파일과 global registry를 추가하지 않는다.
- [x] source set, contracts와 bounded families를 함수 인자로 전달한다.

## 7. Logging Requirements
- [x] Product/Field Debug Log 변경은 없다.
- [x] Development test failure에는 action ID, source-relative file과 stable issue code만 포함한다.
- [x] 절대 경로와 사용자 데이터는 출력하지 않는다.

## 8. State Machine Requirements
- [x] 상태머신이 필요한 runtime 절차가 아니다.
- [x] audit는 동일 입력에 결정적인 issue 순서를 반환한다.

## 9. TDD Plan
- [x] current-source test 실패로 미분류 7개 RED를 확인했다.
- [x] reverse stale fixture test를 먼저 추가한다.
- [x] manifest/family와 audit 최소 구현 후 focused tests를 통과시킨다.
- [x] current presentation fingerprint와 asset build를 재검증한다.

## 10. Implementation Checklist
- [x] backup contracts를 정확한 boundary/durability group에 추가한다.
- [x] attachment conditional families를 추가한다.
- [x] reverse coverage issue type/function을 구현한다.
- [x] current source 양방향 audit를 적용한다.
- [x] focused/current-source tests와 desktop build를 실행한다.

## 11. Validation Checklist
- [x] literal/dynamic/conditional 미분류가 0건이다.
- [x] connected stale contract가 0건이다.
- [x] manifest conflict와 duplicate가 0건이다.
- [x] interaction test path가 모두 존재한다.
- [x] 기능 동작과 사용자 UI는 변경되지 않는다.

## 12. Completion Report
- [x] 최초 current-source audit에서 backup literal action 4개와 attachment conditional expression 3개, 총 7개 미분류 RED를 확인했다.
- [x] stale connected contract fixture를 먼저 추가해 `auditConnectedUiActionCoverage` 부재 RED를 확인했다.
- [x] `core_ui_action_manifest.ts`, `current_conditional_ui_action_families.ts`, `ui_action_inventory.ts`와 대응 테스트를 수정했다.
- [x] CodeMirror가 소유한 `edit-document-body` action까지 current source set에 포함해 잘못된 stale 판정을 제거했다.
- [x] `node --test --experimental-strip-types apps/desktop/tests/ui_action_inventory_tests.ts apps/desktop/tests/current_source_evidence_tests.ts apps/desktop/tests/core_ui_action_manifest_tests.ts apps/desktop/tests/exploration_ui_action_manifest_tests.ts` 결과 21개 통과, 실패 0개를 확인했다.
- [x] `node scripts/build_desktop_assets.mjs`가 성공해 `apps/desktop/dist`를 생성하는 것을 확인했다.
- [x] 다음 Phase 8 gap은 current source/app fingerprint와 요구사항별 실행 증거를 결합하는 fail-closed receipt 생성이다.

## 13. Next Task Decision Hook
- [x] 완료 뒤 current screenshot/evidence receipt 생성을 upgraded profile보다 먼저 수행하기로 결정했다.
- [x] plan 목표가 남으므로 Task 050을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] action boundary나 durability가 실제 callback에서 판단되지 않는다.
- [ ] source parser가 현재 TS 표현을 결정적으로 분류할 수 없다.
