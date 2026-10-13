# Task 046. 그래프 카메라 복원과 변경 저장 연결

## 1. Task Purpose

- [x] `task045`의 검증된 preference camera를 local/global renderer에 복원하고 사용자 pan/zoom 변경을 같은 port로 저장한다.
- [x] `plan.md` Phase 6의 workspace별 camera preference 유지 목표를 완성한다.
- [x] 완료 후 route remount에서도 마지막 유효 camera가 복원되고 빈번한 camera event가 저장 I/O를 폭증시키지 않아야 한다.

## 2. Current Context

- [x] renderer port는 `CameraChanged`와 `setCamera`를 지원하지만 orchestrator가 이벤트를 무시한다.
- [x] React host는 zoom을 component-local 100으로 초기화한다.
- [x] graph preference port는 bounded camera와 native round-trip을 이미 지원한다.

## 3. Scope

### Included

- [x] preference camera와 renderer camera의 pure 변환 및 범위 검증을 추가한다.
- [x] orchestrator/React host가 initial camera를 적용하고 valid camera 변경을 상위 callback으로 전달한다.
- [x] composition root가 camera 저장을 coalesce하고 route remount에 최신 camera를 전달한다.

### Excluded

- [x] node pin position과 layout 결과를 저장하지 않는다.
- [x] visual search, selection, internal node identity를 저장하지 않는다.
- [x] domain/usecase/native topology schema를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Camera mapping

- [x] zoom percent와 renderer ratio를 `ratio = 100 / zoomPercent`로 양방향 변환한다.
- [x] non-finite/out-of-range event는 무시하고 저장하지 않는다.
- [x] initial camera는 renderer mount 완료 후 한 번 적용한다.

### Functional Unit 2. Explicit UI propagation

- [x] local/global host는 동일한 controlled camera preference를 받는다.
- [x] zoom/fit/pan event는 explicit callback으로 composition root에 전달한다.
- [x] programmatic restore가 무한 save loop를 만들지 않는다.

### Functional Unit 3. Coalesced persistence

- [x] camera event burst는 마지막 유효 값 하나로 합쳐 제한된 delay 후 저장한다.
- [x] route dispose 시 pending timer를 정리하며 stale workspace save를 막는다.
- [x] save failure는 current camera/session graph를 되돌리지 않는다.

## 5. Architecture Notes

- [x] renderer adapter -> orchestrator -> React callback -> composition root -> preference port 방향을 유지한다.
- [x] React host와 orchestrator는 Tauri/native storage를 알지 못한다.
- [x] camera는 UI preference이며 domain graph와 authoritative node data에 포함하지 않는다.

## 6. Configuration Rules

- [x] `task045`의 schema-validated immutable preference만 입력으로 사용한다.
- [x] 환경 변수, `localStorage`, runtime config mutation을 추가하지 않는다.

## 7. Logging Requirements

- [x] camera 좌표를 Product Log에 기록하지 않는다.
- [x] Field Debug와 Development console log를 추가하지 않고 fake callback/port assertion으로 검증한다.

## 8. State Machine Requirements

- [x] camera 저장 scheduler는 `Idle | Scheduled | Disposed`로 관리한다.
- [x] scheduled event는 최신 camera만 보존하고 dispose 이후 dispatch하지 않는다.

## 9. TDD Plan

- [x] camera mapping 정상/경계/invalid 테스트를 먼저 작성한다.
- [x] orchestrator initial restore와 CameraChanged forwarding 테스트를 먼저 작성한다.
- [x] coalescing/dispose fake timer 테스트를 먼저 작성한다.
- [x] local/global props 및 composition wiring을 집중 UI 테스트와 build로 검증한다.

## 10. Implementation Checklist

- [x] 실패 테스트를 작성하고 확인한다.
- [x] mapping, scheduler, renderer event 연결의 최소 구현을 작성한다.
- [x] local/global host와 composition preference를 연결한다.
- [x] 전체 회귀, build, browser route remount evidence, visual gate, diff check를 실행한다.

## 11. Validation Checklist

- [x] 저장 camera가 mount 직후 적용된다.
- [x] zoom button과 renderer pan 모두 bounded preference callback을 생성한다.
- [x] event burst가 마지막 한 번만 저장된다.
- [x] route remount에서 zoom/center가 유지된다.
- [x] dispose 후 timer/worker/observer/save callback이 남지 않는다.
- [x] node position과 internal identity가 preference payload에 없다.

## 12. Completion Report

- [x] 변경 파일: camera mapping, scheduler, orchestrator/React host, local/global composition, visual baseline을 갱신했다.
- [x] 테스트 결과: focused 58/58, desktop 전체 394/394, native 3/3, build, visual baseline, validator 4/4, diff check를 통과했다.
- [x] browser evidence: 확대 125% 후 Canvas 왕복과 Graph remount에서 125%가 복원되고 50회 route lifecycle 자원 수가 0으로 수렴했다.
- [x] Phase 6 잔여 gap은 neighbor emphasis, semantic zoom/label collision, 세분화된 empty state다.

## 13. Next Task Decision Hook

- [x] camera persistence가 통과했으므로 neighbor emphasis와 semantic zoom을 `task047`의 다음 우선순위로 선택한다.
- [x] Sigma adapter가 camera event를 안정적으로 제공함을 unit/browser evidence로 확인했다.

## 14. Stop Conditions

- [ ] camera 저장이 renderer vendor type을 composition root에 노출한다.
- [ ] node position을 authoritative data로 저장해야만 구현할 수 있다.
- [ ] 저장 실패가 graph renderer 사용을 막는다.
