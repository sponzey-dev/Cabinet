# Task 024. Durable Canvas relation store와 graph query merge adapter

## 1. Task Purpose

- [x] Canvas relation batch를 재시작 후에도 보존하고 document graph와 조회 시점에 안전하게 병합한다.
- [x] `.tasks/plan.md` Phase 4의 source별 authoritative projection과 dangling-edge 거부 기준을 구현한다.
- [x] 완료 후 base document graph 갱신과 무관하게 Canvas relation이 local/global query reader에서 유지·제거된다.

## 2. Current Context

- [x] Task 023은 canvas 단위 atomic replacement batch와 순수 변환 usecase를 제공한다.
- [x] 기존 durable graph store는 document version source 하나를 center별 snapshot으로 저장한다.
- [x] local/global usecase는 각각 `GraphProjectionStore`, `WorkspaceGraphProjectionReader`를 소비한다.
- [x] Canvas relation을 base snapshot에 직접 쓰면 document reindex가 relation을 지우므로 별도 source store와 composite reader가 필요하다.

## 3. Scope

### Included

- [x] canvas-source snapshot과 document lookup index를 가진 durable relation store를 구현한다.
- [x] base projection과 canvas records를 node/edge identity 기준으로 병합하는 composite adapter를 구현한다.
- [x] replace/restart/empty replacement, stale index, identity conflict, local/global page 계약 테스트를 작성한다.

### Excluded

- [x] DesktopCanvasRuntime mutation wiring과 startup recovery는 다음 태스크로 넘긴다.
- [x] graph UI/renderer를 변경하지 않는다.
- [x] document projection schema를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] canvas snapshot은 checksum/schema/canvas revision/center별 records를 보존한다.
- [x] replacement는 새 source snapshot을 먼저 원자적으로 쓰고 이전/현재 document index를 수렴시킨다.
- [x] stale index는 reader가 source snapshot을 재검증해 stale relation으로 반환하지 않는다.

### Functional Unit 2

- [x] document reader는 해당 document를 포함한 canvas records만 bounded하게 읽는다.
- [x] archived empty batch는 이전 document index와 relation을 제거한다.
- [x] corruption, unsupported schema, I/O failure를 안정적 port error로 매핑한다.

### Functional Unit 3

- [x] composite local read는 base graph revision/status를 유지하며 canvas nodes/edges를 병합한다.
- [x] composite global page는 base cursor/page semantics를 유지하고 각 center relation을 병합한다.
- [x] 같은 identity의 서로 다른 node/edge가 충돌하면 corruption으로 거부하고 dangling edge를 반환하지 않는다.

## 5. Architecture Notes

- [x] filesystem과 serialization은 adapter에만 둔다.
- [x] query usecases는 기존 port 계약을 유지하고 composite adapter만 주입받는다.
- [x] base writer는 composite를 통해 기존 durable store에 위임할 수 있으나 canvas source를 수정하지 않는다.
- [x] freshness revision은 base document revision이며 Canvas revision은 source store 내부 provenance로 유지한다.
- [x] merge는 domain graph validation을 다시 통과해야 한다.

## 6. Configuration Rules

- [x] 새 환경 변수나 외부 설정 파일을 추가하지 않는다.
- [x] per-document canvas source 상한은 adapter 생성자 policy로 검증해 주입한다.
- [x] runtime 중 상한 변경과 숨겨진 조회를 금지한다.

## 7. Logging Requirements

### Product Log

- [x] durable write/read terminal failure만 상위 runtime에서 기록하고 adapter는 원문을 로그하지 않는다.

### Field Debug Log

- [x] source count, merged node/edge count, stale-index count만 허용한다.

### Development Log

- [x] serialized payload 원문을 출력하지 않는다.

## 8. State Machine Requirements

- [x] durable replacement 순서는 `SourcePrepared -> SourceCurrent -> IndexConverged | RecoveryRequired`로 취급한다.
- [x] 이 태스크에서는 stale index를 안전하게 무시하며 다음 태스크에서 startup convergence를 연결한다.

## 9. TDD Plan

- [x] replace/restart/empty replace와 stale reference 테스트를 먼저 작성한다.
- [x] base+canvas local merge 및 node/edge dedupe 테스트를 먼저 작성한다.
- [x] identity conflict와 domain graph 재검증 테스트를 먼저 작성한다.
- [x] global pagination cursor가 base reader와 동일한지 테스트한다.

## 10. Implementation Checklist

- [x] reader port와 실패 테스트를 추가한다.
- [x] durable source/index serializer를 최소 구현한다.
- [x] composite graph store/reader를 구현한다.
- [x] corruption 및 bounded-read 경로를 정리한다.
- [x] targeted tests, rustfmt, `git diff --check`를 실행한다.

## 11. Validation Checklist

- [x] document reindex가 Canvas relation source를 덮어쓰지 않는다.
- [x] archive/empty replacement 후 stale relation이 조회되지 않는다.
- [x] 모든 merged edge endpoint가 merged node에 존재한다.
- [x] local/global cursor와 base freshness가 보존된다.
- [x] filesystem 접근은 adapter에만 존재한다.
- [x] runtime config와 로그 정책을 위반하지 않는다.

## 12. Completion Report

- [x] `schema\t1` checksum source snapshot, revision ref index, bounded reader와 `CompositeGraphProjectionStore`를 추가했다. 최초 실패는 두 adapter module 부재였고 durable/composite 각 2개, durable base graph 5개, Canvas projection 3개, local graph 3개, global graph 2개 테스트가 통과했다.
- [x] 변경 파일 rustfmt와 `git diff --check`가 통과했다. 실제 Desktop mutation wiring과 Canvas 저장 성공 후 projection 실패의 startup recovery는 남은 범위다.

## 13. Next Task Decision Hook

- [x] Desktop Canvas mutation/query wiring을 다음 우선순위로 평가했다.
- [x] `task025.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] source별 projection을 분리하면 기존 query contract를 유지할 수 없다.
- [ ] crash-safe replacement가 원자 파일 경계로 안전하게 복구될 수 없다.
- [ ] merge가 p95 300ms를 위한 bounded index 없이 전체 Canvas scan을 요구한다.
