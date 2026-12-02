# Task 028. 실제 Canvas 미니맵 투영

## 1. Task Purpose
- [x] `CANVAS-021`의 실제 node/viewport bounds 기반 미니맵을 구현한다.
- [x] 현재 고정 장식 marker가 사용자 데이터처럼 보이는 문제를 제거한다.
- [x] 완료 후 Canvas의 실제 공간 위치와 현재 보이는 영역이 축약 화면에 일치해야 한다.

## 2. Current Context
- [x] task027에서 Canvas catalog, archived read-only route와 패키지 재시작을 검증했다.
- [x] Canvas stage는 durable DTO의 node geometry와 viewport를 사용한다.
- [x] 현재 `.canvas-minimap`은 데이터와 무관한 `<i>` 3개를 항상 표시한다.
- [x] 미니맵은 외부 I/O 없이 presentation projection으로 계산할 수 있다.

## 3. Scope
### Included
- [x] node bounds와 visible viewport bounds를 하나의 world extent로 정규화한다.
- [x] 120x72 미니맵에 실제 node marker와 viewport rectangle을 렌더링한다.
- [x] empty Canvas, 음수 좌표, pan과 zoom 경계를 결정적으로 처리한다.
### Excluded
- [x] 미니맵 click-to-pan과 drag navigation은 후속 interaction slice로 남긴다.
- [x] Canvas 저장 schema와 native command는 변경하지 않는다.
- [x] node identity, 제목, 좌표 원문을 사용자-facing 미니맵에 노출하지 않는다.

## 4. Functional Units
### Functional Unit 1. 순수 미니맵 projection
- [x] 입력은 Canvas node geometry, viewport와 surface size다.
- [x] 출력은 bounded minimap node rectangles와 viewport rectangle이다.
- [x] 모든 출력 좌표와 크기는 미니맵 내부에 있어야 한다.
- [x] 유효하지 않은 geometry는 marker에서 제외하고 예외를 발생시키지 않는다.
### Functional Unit 2. 제품 UI 렌더링
- [x] Canvas가 있을 때만 실제 projection을 렌더링한다.
- [x] node가 없으면 가짜 marker 없이 viewport rectangle만 표시한다.
- [x] pan/zoom과 node geometry 변화가 markup의 투영값을 바꿔야 한다.

## 5. Architecture Notes
- [x] 변경 계층은 UI presentation과 React adapter다.
- [x] projection은 React와 DOM에 의존하지 않는 순수 함수로 둔다.
- [x] React는 projection result를 표시만 하며 Canvas 규칙이나 저장 결정을 구현하지 않는다.
- [x] 파일시스템, 환경 변수, 네트워크와 native command 접근을 추가하지 않는다.

## 6. Configuration Rules
- [x] 미니맵 크기, padding과 surface size는 module policy 또는 명시적 인자로 전달한다.
- [x] 환경 설정과 runtime 재설정을 추가하지 않는다.

## 7. Logging Requirements
- [x] Product Log를 추가하지 않는다. 이 계산은 사용자 상태 변경이 아니다.
- [x] Field Debug Log와 Development Log를 추가하지 않는다.
- [x] node title, identity와 좌표를 로그에 기록하지 않는다.

## 8. State Machine Requirements
- [x] 상태머신은 필요하지 않다. 동일 입력에 동일 출력을 내는 무상태 projection이다.
- [x] 기존 Canvas `Ready/ArrangePreview` snapshot을 읽기만 한다.

## 9. TDD Plan
- [x] node와 viewport를 모두 포함하는 projection 실패 테스트를 먼저 작성한다.
- [x] empty node, 음수 좌표, zoom 변화 테스트를 먼저 작성한다.
- [x] React가 고정 `<i>` marker를 제거하고 실제 marker를 표시하는 테스트를 먼저 작성한다.
- [x] 최소 projection과 render 구현 후 focused/full 관련 테스트를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] `canvas_minimap_projection.ts`를 구현한다.
- [x] Canvas surface에서 projection을 사용한다.
- [x] CSS를 실제 node/viewport class 기준으로 교체한다.
- [x] asset build와 `git diff --check`를 실행한다.

## 11. Validation Checklist
- [x] 실제 node 수와 marker 수가 일치한다.
- [x] viewport rectangle은 pan/zoom에 따라 변한다.
- [x] 모든 rectangle은 120x72 내부에 있다.
- [x] empty Canvas에서 node marker가 없다.
- [x] 사용자-facing markup에 node/document/asset 내부 ID가 없다.
- [x] 기존 Canvas 조작과 archived UI 테스트가 회귀하지 않는다.

## 12. Completion Report
- [x] `canvas_minimap_projection.ts`에 실제 node geometry와 현재 viewport를 같은 world extent로 정규화하는 순수 projection을 추가했다.
- [x] React의 고정 `<i>` 3개를 제거하고 실제 node rectangle과 현재 보기 rectangle만 렌더링한다.
- [x] empty Canvas는 viewport만 표시하며, 잘못된 geometry는 marker에서 제외한다.
- [x] 미니맵에는 title, target identity, document/asset identity와 원본 좌표를 표시하지 않는다.
- [x] Canvas 관련 TypeScript 테스트 44건이 통과했고 2,000 node/4,000 edge projection p95는 0.176ms, React preparation p95는 5.185ms였다.
- [x] desktop asset build와 변경 파일 whitespace 검증이 통과했다.
- [x] 남은 위험: 미니맵은 현재 읽기 전용 시각화이며 click/drag navigation은 이번 범위에서 제외했다.

## 13. Next Task Decision Hook
- [x] `CANVAS-022` DOM budget은 2,000/4,000 입력을 250/500 DOM으로 제한하는 기존 테스트와 성능 측정으로 충족됨을 확인했다.
- [x] Phase 5의 명시적 미구현 항목은 revision guard를 갖춘 text card edit command이므로 task029 대상으로 결정했다.

## 14. Stop Conditions
- [ ] 미니맵을 만들기 위해 durable schema 변경이 필요해진다.
- [ ] 실제 viewport 의미가 current transform과 일치하지 않아 사용자 결정이 필요하다.
- [ ] 관련 테스트 또는 asset build가 실패한 채 원인을 해결할 수 없다.
