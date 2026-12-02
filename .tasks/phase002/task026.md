# Task 026. Canvas relation startup recovery와 index convergence

## 1. Task Purpose

- [x] Canvas 저장 성공 후 relation projection이 누락되거나 index가 부분 갱신된 상태를 다음 실행 시 자동 복구한다.
- [x] `.tasks/plan.md` Phase 4의 restart convergence와 explicit recovery 기준을 충족한다.
- [x] 완료 후 사용자가 수동 설정이나 재저장 없이 DesktopCanvasRuntime 시작만으로 current Canvas relation projection이 수렴한다.

## 2. Current Context

- [x] Canvas record와 relation source/index는 서로 다른 atomic file 경계다.
- [x] Task 025는 정상 write path를 연결하지만 두 write 사이 process 종료 시 projection이 누락될 수 있다.
- [x] DurableCanvasRepository는 특정 Canvas 조회만 제공하고 current Canvas 전체 열거 API는 없다.
- [x] relation writer는 current record를 다시 projection하면 idempotent하게 source/index를 수렴시킨다.

## 3. Scope

### Included

- [x] durable repository에 bounded current Canvas scan 결과를 adapter 전용 타입으로 제공한다.
- [x] DesktopCanvasRuntime constructor에서 current Canvas를 relation usecase로 재투영한다.
- [x] missing source, missing/stale ref, archived Canvas, restart idempotency 테스트를 작성한다.

### Excluded

- [x] 사용자용 복구 UI를 추가하지 않는다.
- [x] document graph projection worker 상태머신은 변경하지 않는다.
- [x] background thread나 runtime config reload를 추가하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] scan은 app-data `canvases` root의 workspace/canvas current pointers만 bounded하게 읽는다.
- [x] symlink, 잘못된 encoded identity, pointer/record mismatch, limit 초과는 실패로 거부한다.
- [x] workspace identity와 current `CanvasRecord`를 명시적으로 반환한다.

### Functional Unit 2

- [x] constructor는 immutable recovery limit과 graph policy를 사용해 모든 current record를 순차 재투영한다.
- [x] archived Canvas는 empty replacement로 stale relations를 제거한다.
- [x] 정상 상태에서 반복 실행해도 source revision과 조회 결과가 변하지 않는다.

### Functional Unit 3

- [x] missing source와 missing/stale ref가 시작 시 재생성된다.
- [x] corruption/limit/storage failure는 `CANVAS_GRAPH_STARTUP_RECOVERY_FAILED`로 constructor를 실패시킨다.
- [x] 문서/파일명/URL/text 원문은 startup error나 로그에 포함하지 않는다.

## 5. Architecture Notes

- [x] filesystem scan은 durable Canvas adapter의 명시적 recovery API다.
- [x] Desktop constructor는 composition root에서 usecase와 adapters를 조립한다.
- [x] 변환 규칙은 기존 `ProjectCanvasGraphRelationsUsecase`를 재사용한다.
- [x] usecase와 domain은 directory 구조를 알지 못한다.

## 6. Configuration Rules

- [x] 외부 환경/설정 파일을 추가하지 않는다.
- [x] scan limit은 constructor 내부 검증된 상수로 1회 사용한다.
- [x] 실행 중 recovery policy 변경이나 환경 재조회를 금지한다.

## 7. Logging Requirements

### Product Log

- [x] startup recovery 성공 per-canvas 로그를 남기지 않는다.
- [x] terminal constructor error는 stable code만 반환한다.

### Field Debug Log

- [x] 추가하지 않는다. 필요 시 scanned/reprojected count만 허용한다.

### Development Log

- [x] fixture identity는 테스트에서만 사용한다.

## 8. State Machine Requirements

- [x] startup flow를 `Discovering -> Reprojecting -> Ready | Failed`로 명시한다.
- [x] 하나라도 실패하면 부분 성공을 Ready로 표시하지 않는다.

## 9. TDD Plan

- [x] current Canvas bounded scan/restart 테스트를 먼저 작성한다.
- [x] relation source 삭제 후 constructor recovery 테스트를 먼저 작성한다.
- [x] ref 삭제/복원 및 archived cleanup 테스트를 먼저 작성한다.
- [x] corruption/limit failure와 기존 startup smoke를 회귀 실행한다.

## 10. Implementation Checklist

- [x] 실패하는 adapter/desktop recovery 테스트를 확인한다.
- [x] bounded current Canvas discovery를 구현한다.
- [x] constructor startup projection convergence를 구현한다.
- [x] idempotency와 failure mapping을 정리한다.
- [x] targeted tests와 형식 검사를 실행한다.

## 11. Validation Checklist

- [x] 사용자 수동 설정이나 Canvas 재저장이 필요 없다.
- [x] current revision만 relation source가 된다.
- [x] archived Canvas relation이 부활하지 않는다.
- [x] startup scan은 상한 없이 directory 전체를 읽지 않는다.
- [x] 민감 원문이 오류/로그에 노출되지 않는다.
- [x] 외부 I/O는 adapter/composition root에만 있다.

## 12. Completion Report

- [x] `DurableCanvasRepository`에 adapter 전용 current-record discovery를 추가하고 `DesktopCanvasRuntime` 시작 시 기존 projection usecase를 재실행했다. 복구 상한은 불변 상수 1,000개이며 실패는 `CANVAS_GRAPH_STARTUP_RECOVERY_FAILED`로 축약한다.
- [x] 누락 API와 source 삭제 재시작 테스트가 먼저 실패한 것을 확인했다. adapter 테스트 6개와 desktop Canvas runtime 테스트 9개가 모두 통과했고 `git diff --check`도 통과했다. Phase 4에는 cursor 안정성, freshness 및 표준 profile 300ms 증거가 남았다.

## 13. Next Task Decision Hook

- [x] Phase 4 cursor, dangling-edge, freshness, 300ms 검증을 대조했다.
- [x] `task027.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] current Canvas를 bounded하게 발견할 수 없다.
- [ ] startup recovery가 source/index authority를 판별할 수 없다.
- [ ] constructor에서 실패를 안정적으로 전달할 수 없다.
