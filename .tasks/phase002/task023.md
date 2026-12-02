# Task 023. Canvas 관계 projection의 내부 계약과 변환 유스케이스

## 1. Task Purpose

- [x] Canvas edge를 문서 revision graph와 독립적인 authoritative relation projection으로 표현할 내부 계약을 만든다.
- [x] `.tasks/plan.md` Phase 4의 마지막 relation writer input인 canvas relation을 안전하게 투영할 기반을 마련한다.
- [x] 완료 후 Canvas record를 document-centered relation records로 결정적으로 변환하고 archived/text-only 관계를 명시적으로 제외할 수 있다.

## 2. Current Context

- [x] Canvas는 durable revision과 document/attachment/external/text node 및 edge를 이미 보유한다.
- [x] document graph projection은 document version writer가 전체 replace하므로 Canvas mutation이 같은 record를 직접 수정하면 갱신 순서에 따라 관계가 유실된다.
- [x] `GraphEdgeKind::CanvasRelation`은 domain/durable serializer에 존재하지만 writer가 없다.
- [x] local/global graph query는 document-centered graph records를 소비한다.

## 3. Scope

### Included

- [x] Canvas relation projection record와 atomic writer port를 정의한다.
- [x] Canvas record를 document-centered node/edge relation records로 변환하는 순수 유스케이스를 구현한다.
- [x] document-document, document-attachment, document-external, text-card, archived Canvas 계약 테스트를 작성한다.

### Excluded

- [x] durable 파일 저장과 query merge adapter는 다음 태스크로 넘긴다.
- [x] DesktopCanvasRuntime mutation wiring은 durable adapter 검증 후 수행한다.
- [x] Canvas UI나 graph renderer를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] projection batch는 canvas identity/revision을, record는 center document와 relation nodes/edges를 명시한다.
- [x] edge identity는 canvas ID와 Canvas edge ID를 포함해 workspace graph에서 충돌하지 않는다.
- [x] writer는 canvas 단위 atomic replace를 요구해 이전 revision relation 제거가 가능해야 한다.

### Functional Unit 2

- [x] Document, Attachment, ExternalLink target을 기존 GraphNode kind로 변환한다.
- [x] TextCard가 한쪽이라도 포함된 edge는 topology projection에서 제외하고 Canvas 내부에는 유지한다.
- [x] document endpoint가 없는 edge는 document-centered topology에서 제외한다.

### Functional Unit 3

- [x] document-document edge는 양쪽 center record에 동일 identity로 나타난다.
- [x] document-attachment/external edge는 document endpoint center record에 나타난다.
- [x] Archived Canvas는 빈 replacement를 기록해 이전 relation을 제거하도록 한다.

## 5. Architecture Notes

- [x] Canvas-to-graph mapping은 usecase에 두며 durable schema와 filesystem은 알지 못한다.
- [x] port는 domain GraphNode/GraphEdge와 Canvas/Document value object만 사용한다.
- [x] document revision graph와 canvas relation graph를 저장 단계에서 합치지 않는다.
- [x] query merge는 외부 composite adapter 책임으로 남긴다.
- [x] UI/renderer 타입은 계약에 포함하지 않는다.

## 6. Configuration Rules

- [x] 환경 변수와 외부 설정을 추가하지 않는다.
- [x] projection relation 상한은 생성 시 검증된 policy로 명시한다.
- [x] runtime 중 상한 변경이나 숨겨진 config 조회를 금지한다.

## 7. Logging Requirements

### Product Log

- [x] 성공 relation별 로그는 남기지 않는다.
- [x] projection terminal failure만 stable error code로 허용한다.

### Field Debug Log

- [x] canvas/document ID나 URL 대신 node/edge/skipped count만 허용한다.

### Development Log

- [x] 상세 target 값은 테스트 fixture에서만 사용한다.

## 8. State Machine Requirements

- [x] projection 변환 자체는 순수 함수이며 새 상태머신이 필요하지 않다.
- [x] durable 적용은 `ReplaceRequested -> Replaced | Failed` 의미를 port operation 하나로 유지한다.

## 9. TDD Plan

- [x] fake writer를 사용해 document-document 양방향 center record 테스트를 먼저 작성한다.
- [x] attachment/external mapping과 text/no-document skip 테스트를 먼저 작성한다.
- [x] archived replacement 및 relation limit 실패 테스트를 먼저 작성한다.
- [x] 최소 usecase/port 구현 후 Canvas domain 회귀를 실행한다.

## 10. Implementation Checklist

- [x] 실패하는 usecase 테스트를 작성하고 확인한다.
- [x] projection record, policy, error, writer port를 추가한다.
- [x] 순수 mapper/usecase를 최소 구현한다.
- [x] 중복 변환을 record builder로 정리하고 계층 의존성을 검사한다.
- [x] targeted tests, rustfmt, `git diff --check`를 실행한다.

## 11. Validation Checklist

- [x] 모든 edge endpoint가 record node에 존재한다.
- [x] 동일 Canvas edge identity가 center별로 안정적이다.
- [x] archived replacement가 stale relation 제거 의도를 보존한다.
- [x] text 원문과 외부 URL이 로그에 기록되지 않는다.
- [x] filesystem/DB/UI/환경 접근이 usecase에 없다.
- [x] 외부 저장은 fake writer로 대체 가능하다.

## 12. Completion Report

- [x] `canvas_graph_projection` port/usecase와 3개 TDD fixture를 추가했다. 최초 실패는 port/usecase module 부재였고 최소 구현 후 새 테스트 3개와 Canvas lifecycle 3개, mutation 7개, recovery 2개가 통과했다.
- [x] 변경 파일 rustfmt와 `git diff --check`가 통과했다. durable source/index 정합성, query merge 충돌 검증, Canvas mutation/restart recovery wiring은 후속 위험으로 남긴다.

## 13. Next Task Decision Hook

- [x] durable canvas relation store와 composite query adapter 범위를 결정했다.
- [x] `task024.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] Graph domain이 Canvas target을 안전하게 표현할 수 없다.
- [ ] relation source별 저장 분리가 기존 projection freshness 계약과 충돌한다.
- [ ] archived replacement 의미를 atomic port로 표현할 수 없다.
