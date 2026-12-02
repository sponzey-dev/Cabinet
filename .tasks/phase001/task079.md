# Task 079. 대용량 hunk bounded 탐색

## 1. Task Purpose
- [x] 비교와 복원 확인 화면에서 한 번에 렌더링하는 hunk 수를 제한해 큰 이력의 UI 정지를 방지한다.
- [x] `.tasks/plan.md`의 1,000 hunk fixture, keyboard 탐색, 큰 DOM 방지 목표에 기여한다.
- [x] 완료 후 사용자는 이전/다음 구간 버튼으로 모든 hunk를 순서대로 탐색하고 DOM에는 bounded window만 존재한다.

## 2. Current Context
- [x] diff usecase는 bounded 결과를 반환하지만 허용 범위 안에서 많은 hunk가 생성될 수 있다.
- [x] 현재 `renderDiffHunks`는 모든 hunk를 한 번에 DOM에 생성한다.
- [x] Task 077의 restore confirmation과 기존 version compare가 같은 renderer를 사용한다.
- [x] 내부 ID 비노출과 중앙 compare workspace 계약을 유지해야 한다.

## 3. Scope
### Included
- [x] pure hunk window 모델과 이전/다음 전이를 만든다.
- [x] compare와 restore confirmation에 동일한 50 hunk window를 연결한다.
- [x] 현재 범위/전체 개수, 이전/다음 accessible action, 경계 disabled 상태를 렌더링한다.
### Excluded
- [x] diff usecase의 byte/line/hunk limit을 변경하지 않는다.
- [x] background diff operation을 구현하지 않는다.
- [x] 화면 픽셀 기반 가변 높이 virtualization을 도입하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 total hunk count, start index, fixed window size이며 출력은 start/end, visible slice, previous/next 가능 여부다.
- [x] 음수, 범위 초과, 빈 목록 입력을 결정적으로 보정한다.
- [x] 이전/다음 이벤트는 최대 한 window만 이동하고 마지막 partial window를 지원한다.
### Functional Unit 2
- [x] compare와 restore confirmation에서 최대 50개 hunk만 렌더링한다.
- [x] 버튼은 명시적 accessible name과 `data-action`을 가지며 키보드 기본 동작을 지원한다.
- [x] diff 대상이 바뀌면 첫 window로 초기화한다.
### Functional Unit 3
- [x] 1,000 hunk fixture에서 첫 50개만 DOM에 존재함을 검증한다.
- [x] 다음 window 전이에서 51~100 구간이 선택되는 pure test를 작성한다.
- [x] 내부 version token은 범위 문구와 control attribute에 포함하지 않는다.

## 5. Architecture Notes
- [x] window 계산은 framework-free presentation 모듈에 둔다.
- [x] React adapter는 모델 결과를 렌더링하고 UI event만 상태 전이로 전달한다.
- [x] domain/usecase/client diff 계약을 변경하지 않는다.
- [x] 외부 I/O, 전역 상태, 숨겨진 설정을 추가하지 않는다.

## 6. Configuration Rules
- [x] window size 50은 module policy로 명시하고 외부 설정으로 노출하지 않는다.
- [x] runtime 중 window size를 변경하지 않는다.
- [x] 환경 변수와 설정 파일을 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 순수 UI 탐색이므로 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] DOM 개수와 전이 테스트로 대체한다.

## 8. State Machine Requirements
- [x] `Window(start) -> NextRequested -> Window(nextStart)`를 정의한다.
- [x] `Window(start) -> PreviousRequested -> Window(previousStart)`를 정의한다.
- [x] 첫/마지막 경계 이벤트는 동일 상태를 반환한다.
- [x] diff identity 변경 이벤트는 start 0으로 초기화한다.

## 9. TDD Plan
- [x] empty/first/middle/last window와 경계 전이 RED 테스트를 먼저 작성한다.
- [x] 1,000 hunk 렌더 개수와 navigation control RED 테스트를 작성한다.
- [x] 기존 small diff와 restore confirmation 회귀를 함께 실행한다.
- [x] asset build와 diff check를 실행한다.

## 10. Implementation Checklist
- [x] pure model tests를 먼저 추가한다.
- [x] 최소 window model을 구현한다.
- [x] React compare/restore renderer를 공통 component로 연결한다.
- [x] 관련 tests와 build를 실행한다.

## 11. Validation Checklist
- [x] 한 화면에 최대 50개 hunk만 렌더링된다.
- [x] 모든 hunk는 순차 window로 도달 가능하다.
- [x] 빈 diff와 마지막 partial window가 안전하다.
- [x] keyboard 접근 가능한 native button을 사용한다.
- [x] 내부 ID/path가 새 DOM에 없다.
- [x] domain/usecase 의존 방향이 변하지 않는다.

## 12. Completion Report
- [x] 변경 파일과 window 정책을 기록한다.
- [x] RED/GREEN 결과를 기록한다.
- [x] 남은 실제 packaged interaction 검증 범위를 기록한다.

완료 결과:

- framework-free `DocumentDiffHunkWindow`를 추가하고 50개 고정 window, empty/overflow 보정, 이전/다음 경계 전이를 구현했다.
- compare와 restore confirmation은 같은 React window component를 사용한다. 1,000 hunk 입력에서도 DOM에는 첫 50개만 존재하며 모든 구간은 native button으로 순차 접근 가능하다.
- 현재 범위와 전체 hunk 수를 `aria-live` 상태로 표시하고 첫/마지막 경계 action을 disabled 처리했다.
- diff 대상 변경 시 hunk 배열 변경을 감지해 첫 window로 초기화한다.
- 기존 `data-diff-target` 내부 version token 속성을 제거했다.
- RED 단계에서 window module 부재와 1,000개 전체 DOM 렌더를 확인했다.
- GREEN 검증: 관련 Node 테스트 36개 통과, desktop asset build 통과, `git diff --check` 통과.
- 남은 범위는 실제 packaged macOS에서 keyboard-only history/diff/restore cancel/confirm 흐름을 검증하는 것이다.

## 13. Next Task Decision Hook
- [x] packaged keyboard/focus smoke와 async large diff 중 다음 우선순위를 평가한다.
- [x] 다음 독립 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [x] React 상태가 diff 대상 변경 시 안정적으로 초기화되지 않는다.
- [x] bounded rendering을 적용하면 diff 내용 순서가 손실된다.
- [x] 테스트에서 1,000 hunk DOM 범위를 검증할 수 없다.
