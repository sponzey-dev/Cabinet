# Task 034. Sigma topology renderer presentation adapter

## 1. Task Purpose

- [x] application-owned topology renderer port를 승인된 Sigma/Graphology 구현에 연결한다.
- [x] Phase 015 Phase 5의 renderer mount/update/camera/event/dispose 산출물에 기여한다.
- [x] 완료 후 renderer vendor는 presentation adapter 안에만 존재하고 fake runtime으로 모든 lifecycle을 검증할 수 있어야 한다.

## 2. Current Context

- [x] Task 032에서 exact dependencies와 vendor-neutral port를 승인했다.
- [x] Task 033에서 desktop local tests 360건을 녹색으로 복구했다.
- [x] 현재 React topology는 여전히 hand-written SVG/circular renderer를 사용한다.
- [x] worker layout은 별도 후속 태스크로 분리한다.

## 3. Scope

### Included

- [x] renderer-neutral model을 Graphology graph attributes로 변환한다.
- [x] Sigma mount/update/resize/focus/fit/camera/node event bridge를 구현한다.
- [x] listener와 Sigma renderer를 한 번만 해제하는 deterministic dispose를 구현한다.

### Excluded

- [x] ForceAtlas2 worker lifecycle은 다음 태스크에서 구현한다.
- [x] React route의 기존 visual host를 이 태스크에서 교체하지 않는다.
- [x] graph query/domain/durable schema를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Graph mapping

- [x] 입력은 opaque node/edge key와 safe display attributes인 `TopologyRendererModel`이다.
- [x] 출력은 Sigma가 요구하는 좌표, label, size, color, z-index를 가진 Graphology multi-directed graph다.
- [x] dangling edge와 duplicate key는 stable adapter error로 거부한다.

### Functional Unit 2. Renderer lifecycle and camera

- [x] mount는 host와 model을 받고 renderer를 정확히 한 번 생성한다.
- [x] update/resize/focus/fit/setCamera는 mounted renderer에만 전달한다.
- [x] node click/double-click과 camera update를 renderer-neutral event로 변환한다.

### Functional Unit 3. Disposal

- [x] subscribe가 반환한 해제 함수는 해당 application listener만 제거한다.
- [x] dispose는 vendor event, renderer resource, application listeners를 모두 제거한다.
- [x] dispose 이후 update나 event가 전달되지 않고 중복 dispose는 무해하다.

## 5. Architecture Notes

- [x] Sigma/Graphology imports는 presentation adapter 파일에만 둔다.
- [x] controller와 renderer port는 vendor type을 import하지 않는다.
- [x] renderer가 repository, native command, filesystem을 조회하지 않는다.
- [x] vendor runtime factory를 주입해 WebGL 없는 unit test에서 lifecycle을 검증한다.

## 6. Configuration Rules

- [x] renderer settings는 immutable constructor policy로 전달한다.
- [x] 환경 변수, 설정 파일, runtime vendor switch를 추가하지 않는다.

## 7. Logging Requirements

- [x] adapter 자체는 logger를 숨겨서 조회하지 않는다.
- [x] stable error code만 controller가 Product/Field Debug 정책에 따라 분류할 수 있게 반환한다.
- [x] title, key, graph payload를 로그에 기록하지 않는다.

## 8. State Machine Requirements

- [x] `topology_renderer_port.ts`의 lifecycle reducer가 상위 controller 상태의 기준이다.
- [x] adapter는 unmounted/mounted/disposed 내부 lifecycle만 명시적으로 유지한다.
- [x] invalid operation은 stable error를 발생시키고 boolean 조합을 만들지 않는다.

## 9. TDD Plan

- [x] graph mapping, event bridge, update, camera, disposal tests를 먼저 작성한다.
- [x] dangling edge, duplicate mount, post-dispose operation 실패를 검증한다.
- [x] 최소 adapter를 작성한 뒤 local desktop gate를 실행한다.

## 10. Implementation Checklist

- [x] failing tests를 작성하고 확인한다.
- [x] production Graphology mapper와 Sigma runtime wrapper를 구현한다.
- [x] vendor-neutral adapter lifecycle을 구현한다.
- [x] tests, type import, diff, local desktop gate를 검증한다.

## 11. Validation Checklist

- [x] vendor imports가 adapter 파일 밖으로 누출되지 않는다.
- [x] safe labels만 renderer attributes에 들어간다.
- [x] dangling edge와 lifecycle misuse가 stable error로 실패한다.
- [x] click/activate/camera events가 정확히 한 번 전달된다.
- [x] dispose 후 live vendor resources와 subscriptions가 0이다.
- [x] desktop local tests가 모두 통과한다.

## 12. Completion Report

- [x] `sigma_topology_renderer_adapter.ts`와 adapter tests를 추가했다. Sigma는 mount 시 dynamic import해 WebGL 부재가 semantic/test path의 module load를 막지 않게 했다.
- [x] adapter/port tests 6건, desktop asset build, local desktop tests 363건이 통과했다.
- [x] renderer가 실제 topology 위치를 받기 전에 ForceAtlas2 worker adapter를 구현하는 것이 다음 우선순위다.

## 13. Next Task Decision Hook

- [x] production renderer adapter가 검증되어 ForceAtlas2 worker adapter Task 035를 생성했다.
- [x] lifecycle 실패가 남지 않았다.

## 14. Stop Conditions

- [ ] Sigma v3 API가 WebView lifecycle 요구를 구현할 수 없다.
- [ ] vendor 타입을 application contract에 노출하지 않고 event/camera bridge를 만들 수 없다.
