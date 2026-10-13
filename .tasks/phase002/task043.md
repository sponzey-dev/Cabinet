# Task 043. 토폴로지 키보드 탐색과 보조기기 요약

## 1. Task Purpose

- [x] 전역/로컬 그래프가 공유하는 semantic list를 한 개의 예측 가능한 Tab stop과 방향키 탐색으로 만든다.
- [x] Phase 6의 keyboard roving focus, screen-reader summary, reduced/high-contrast 접근성 목표에 기여한다.
- [x] 완료 후 pointer 없이 node를 순회·선택·열 수 있고 현재 그래프/선택 상태가 보조기기에 전달되어야 한다.

## 2. Current Context

- [x] `ReactTopologyVisualHost`는 renderer와 동기화된 semantic node list를 제공한다.
- [x] 현재 각 node의 선택과 열기 버튼이 모두 Tab 순서에 들어가 대규모 그래프에서 탐색 비용이 커진다.
- [x] selected node와 node count를 설명하는 live summary가 없다.

## 3. Scope

### Included

- [x] ArrowUp/Down, Home/End를 처리하는 pure roving-focus policy를 추가한다.
- [x] semantic list에 정확히 한 node Tab stop을 두고 Enter로 navigable node를 연다.
- [x] node/edge count와 현재 선택 label의 screen-reader summary 및 forced-colors 스타일을 추가한다.

### Excluded

- [x] global shortcut이나 custom key binding 설정을 추가하지 않는다.
- [x] renderer canvas 자체를 accessibility tree에 노출하지 않는다.
- [x] speech synthesis 또는 OS별 accessibility SDK를 추가하지 않는다.

## 4. Functional Units

### Functional Unit 1. Roving focus policy

- [x] empty/single/multiple list와 unknown current key를 deterministic하게 처리한다.
- [x] 끝에서 방향키 이동은 순환하고 Home/End는 첫/마지막으로 이동한다.
- [x] policy는 React/DOM에 의존하지 않는다.

### Functional Unit 2. Semantic keyboard interaction

- [x] 선택 node button 하나만 `tabIndex=0`이며 나머지는 -1이다.
- [x] focus 이동은 DOM focus와 focused key를 함께 갱신한다.
- [x] Enter는 navigable node activation, click은 selection을 유지한다.

### Functional Unit 3. Assistive presentation

- [x] summary는 graph count와 selected user-facing label만 포함한다.
- [x] internal identity, filename, path는 summary에 포함하지 않는다.
- [x] forced-colors에서 focus, center, selected state가 색상만으로 사라지지 않는다.

## 5. Architecture Notes

- [x] keyboard policy는 renderer-neutral presentation helper다.
- [x] DOM focus는 React adapter에만 존재하며 controller/usecase/domain을 변경하지 않는다.
- [x] canvas renderer는 계속 `aria-hidden`; semantic companion만 접근성 계약을 제공한다.

## 6. Configuration Rules

- [x] 접근성 동작은 기본 제공하며 환경 변수나 외부 설정을 요구하지 않는다.
- [x] `prefers-reduced-motion` 기존 bootstrap/browser preference 사용을 유지한다.

## 7. Logging Requirements

- [x] focus/keyboard 이동 로그를 추가하지 않는다.
- [x] summary content를 로그로 기록하지 않는다.

## 8. State Machine Requirements

- [x] focused key는 `None | Focused(node)`로 명시하며 node set 변경 시 selected/first/none 순서로 reconcile한다.
- [x] renderer selected state와 DOM focused state를 같은 boolean으로 추론하지 않는다.

## 9. TDD Plan

- [x] pure focus policy의 edge/wrap/Home/End 테스트를 먼저 작성한다.
- [x] SSR에서 tab stop 수, summary, hidden open-button tab order 테스트를 먼저 작성한다.
- [x] CSS high-contrast contract 테스트를 추가한다.

## 10. Implementation Checklist

- [x] 실패 테스트를 작성하고 확인한다.
- [x] pure focus helper와 React refs/key handler를 구현한다.
- [x] accessibility summary와 forced-colors CSS를 구현한다.
- [x] focused/full tests, build, visual gate, diff check를 실행한다.

## 11. Validation Checklist

- [x] 빈 graph는 focus 이동에서 예외를 발생시키지 않는다.
- [x] semantic node 수와 무관하게 기본 Tab stop은 하나 이하이다.
- [x] selected label만 사용자 요약에 노출된다.
- [x] mouse selection/open 동작이 회귀하지 않는다.
- [x] local/global renderer lifecycle과 visual evidence가 통과한다.

## 12. Completion Report

- [x] `react_topology_visual_host.ts`, accessibility tests, forced-colors CSS와 Phase 015 browser evidence를 변경했다. 전체 desktop 380/380, validator, asset build, `git diff --check`가 통과했다.
- [x] 실제 browser에서 ArrowDown focus 이동, Enter 문서 열기, Home 전환 후 worker/observer 0을 검증했다. Phase 6에는 local/global shared search와 preference 복원이 남았다.

## 13. Next Task Decision Hook

- [x] 접근성 계약이 통과해 global/local shared search를 Task 044로 정의한다.
- [x] CDP key dispatch와 activeElement 검증이 안정적으로 통과했다.

## 14. Stop Conditions

- [ ] semantic companion이 renderer node와 안정적으로 동기화되지 않는다.
- [ ] keyboard activation이 기존 route action을 우회해야 한다.
