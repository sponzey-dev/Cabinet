# Task 060. 문서 탭 인스펙터와 첨부 연결 해제 확인

## 1. Task Purpose
- [x] 연결 문서, 첨부 파일, 문서 이력을 하나의 고정 폭 `DocumentInspector` 탭 영역으로 통합한다.
- [x] 문서 화면의 세로 누적과 산만한 액션 배치를 줄여 `.tasks/plan.md` Phase 6 UI 목표에 기여한다.
- [x] 첨부 연결 해제 전에 영향 범위를 한국어로 명확히 확인하고 파일 원본은 보관함에 남는다는 사실을 표시한다.

## 2. Current Context
- [x] Task 059에서 첨부 panel과 실제 revisioned import/unlink workflow가 연결되었다.
- [x] 기존 세 section 세로 누적을 확인했다.
- [x] 기존 연결 해제가 즉시 실행되는 상태를 확인했다.
- [x] 기존 modal keyboard/focus restoration policy와 explicit authoring state를 재사용했다.

## 3. Scope
### Included
- [x] `links | attachments | history` 명시적 탭 상태와 접근 가능한 tablist를 추가한다.
- [x] 선택한 탭의 panel만 렌더링하고 기존 기능 callback/state를 그대로 전달한다.
- [x] 첨부 연결 해제 요청, 취소, 확인 dialog를 추가하고 확인 시에만 native unlink callback을 호출한다.
### Excluded
- [ ] 문서 정보/속성 편집 탭은 별도 목표가 정의될 때까지 추가하지 않는다.
- [ ] asset object 삭제 command와 OS 기본 앱 열기는 구현하지 않는다.
- [ ] 이력 diff/restore backend 계약은 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 `DocumentInspectorTab`과 기존 links/assets/history snapshot이며 출력은 한 개의 선택된 panel이다.
- [x] 탭은 한국어 label, `role=tab`, `aria-selected`, stable `data-action`을 가진다.
- [x] native button keyboard/click activation을 사용하고 선택 변경은 presentation state만 바꾼다.

### Functional Unit 2
- [x] 연결 해제 버튼은 confirmation state를 열고 즉시 native command를 호출하지 않는다.
- [x] dialog는 선택 파일명과 원본 보존 문구를 표시한다.
- [x] 취소/Escape는 기존 focus restoration policy를 사용하고 확인만 unlink callback을 호출한다.

### Functional Unit 3
- [x] mutation 중에는 확인 버튼을 비활성화하고 중복 제출을 차단한다.
- [x] 성공 readback 뒤 dialog를 닫고 첨부 목록과 이력을 갱신한다.
- [x] 실패 시 dialog를 유지하고 안전한 실패 상태와 다시 시도 액션을 제공한다.

## 5. Architecture Notes
- [x] tab/confirmation state를 UI adapter의 명시적 union으로 구현했다.
- [x] native unlink I/O는 기존 controller/transport boundary를 재사용한다.
- [x] workbench는 presentation composition만 담당한다.
- [x] 내부 document/asset/version ID는 visible text에 렌더링하지 않는다.

## 6. Configuration Rules
- [x] 환경 변수와 외부 설정 파일을 추가하지 않았다.
- [x] 탭 기본값은 `links` presentation default로 고정했다.
- [x] 기존 bootstrap dependency만 사용했다.

## 7. Logging Requirements
### Product Log
- [x] 탭 전환과 dialog open/cancel 로그는 추가하지 않았다.
- [x] 실제 unlink는 기존 backend mutation 경계를 사용한다.
### Field Debug Log
- [x] 추가하지 않았다.
### Development Log
- [x] 상태/콜백 테스트로 대체하고 프로덕션 console 로그를 추가하지 않았다.

## 8. State Machine Requirements
- [x] inspector tab을 `links | attachments | history` union으로 표현한다.
- [x] unlink confirmation을 `Closed | Confirming | Submitting | Failed` union으로 표현한다.
- [x] 모든 전이를 순수 함수로 테스트한다.
- [x] boolean 조합을 추가하지 않았다.

## 9. TDD Plan
- [x] 기존 세 panel 동시 렌더를 드러내는 실패 테스트를 먼저 작성했다.
- [x] 각 탭의 label/selected state/단일 panel 렌더를 테스트했다.
- [x] 순수 전이 테스트로 확인 전 제출 불가와 취소/확인/재시도를 검증했다.
- [x] mutation 진행/실패 상태와 내부 식별자 비노출을 테스트했다.
- [x] 최소 구현 후 CSS와 action contract를 정리했다.

## 10. Implementation Checklist
- [x] 실패 테스트를 작성하고 RED 4건을 확인했다.
- [x] inspector tab state 계약과 순수 transition을 추가했다.
- [x] authoring workbench에서 세 panel을 tabbed inspector로 통합했다.
- [x] attachment panel unlink 요청과 confirmation dialog를 분리했다.
- [x] entry/controller mutation state와 dialog transition을 연결했다.
- [x] action manifest를 갱신했다. 새 문구는 component-local 고정 문구이며 catalog 통합은 후속 UI catalog 정리 범위다.
- [x] responsive/overflow/action geometry CSS를 보강했다.
- [x] 관련 TS tests, asset build, browser geometry, diff check를 실행했다.

## 11. Validation Checklist
- [x] 한 시점에 inspector panel 하나만 보인다.
- [x] 탭 전환은 document body/save state와 분리됐다.
- [x] 연결 해제는 확인 전 실행되지 않는다.
- [x] dialog가 원본 파일 비삭제 의미를 표시한다.
- [x] 중복 제출이 차단되고 실패 후 재시도가 가능하다.
- [x] 모든 action에 접근 가능한 이름과 stable identity가 있다.
- [x] raw ID, token, path, error code가 visible text에 없다.
- [x] 설정/로그/계층 정책을 위반하지 않는다.

## 12. Completion Report
- [x] `document_inspector_state.ts`를 추가하고 workbench, attachment panel, desktop entry, core action manifest와 CSS를 갱신했다.
- [x] Task 059에서 발견된 `onAsset*` callback 이름 불일치를 수정해 실제 버튼이 활성화되게 했다.
- [x] RED는 상태 모듈 부재, tablist 부재, panel 동시 렌더, unlink dialog 부재 4건이었다.
- [x] GREEN은 focused 49 tests, entry wiring 1 test, 최종 dialog/state 15 tests 통과다.
- [x] desktop asset build와 diff check가 통과했다.
- [x] browser geometry는 35 route/viewport run, 134 action, action gap 0으로 통과했다.
- [x] 다음 핵심 간극은 authoritative diff가 attachment snapshot을 비교하지 않는 점이다. OS open은 이후로 남긴다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표는 아직 미달성이다.
- [x] attachment-aware diff core 계약을 다음 우선순위로 선택했다.
- [x] Task 061을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] destructive asset 삭제 정책에 사용자 결정이 필요하다.
- [ ] 테스트/시각 검증 환경이 없다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] AGENTS와 충돌한다.
