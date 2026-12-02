# Task 027. Global topology cursor와 composite page 무결성

## 1. Task Purpose

- [x] Phase 4의 전역 topology가 Canvas relation 합성 이후에도 안정적인 keyset cursor로 모든 projection을 중복·누락 없이 반환하게 한다.
- [x] `GRF-001`, `GRF-005`의 authoritative current graph와 bounded progressive loading 목표에 기여한다.
- [x] 완료 후 첫 페이지 cursor를 다음 요청에 전달하면 정렬된 다음 projection만 반환되고 모든 edge endpoint가 같은 응답에 존재한다.

## 2. Current Context

- [x] base durable graph reader는 center document identity 순서의 keyset cursor를 제공한다.
- [x] composite reader는 base page마다 Canvas relation을 합성하고 base cursor를 전달한다.
- [x] 현재 desktop integration은 첫 페이지만 검증하며 다음 페이지, restart, Canvas 합성 이후 cursor 안정성을 증명하지 않는다.
- [x] Task 026으로 누락된 Canvas relation source/index는 시작 시 수렴한다.

## 3. Scope

### Included

- [x] desktop global query의 2페이지 cursor roundtrip을 검증한다.
- [x] Canvas relation이 포함된 페이지와 포함되지 않은 페이지 사이에서 중복·누락·dangling edge가 없는지 검증한다.
- [x] 잘못된 cursor와 node/edge cap 조합이 조용한 데이터 손실을 만들지 않도록 계약을 고정한다.

### Excluded

- [x] renderer, layout, camera를 변경하지 않는다.
- [x] UI progressive-load 버튼을 구현하지 않는다.
- [x] 5,000-document 성능 fixture와 p95 측정 harness는 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1. Stable composite cursor

- [x] 입력은 workspace, optional center cursor, projection/node/edge bounds다.
- [x] 출력 cursor는 마지막으로 소비한 center identity이며 다음 페이지는 그 뒤부터 시작한다.
- [x] 같은 durable state에서 반복한 요청은 동일한 page와 cursor를 반환한다.
- [x] malformed cursor는 stable invalid-input으로 실패한다.

### Functional Unit 2. Page graph integrity

- [x] Canvas relation을 합성한 각 page의 node와 edge는 identity 기준으로 중복되지 않는다.
- [x] 반환 edge의 source와 target은 같은 response node set에 존재한다.
- [x] projection cap 때문에 다음 page가 있으면 cursor를 반환하고 마지막 page는 cursor를 반환하지 않는다.

### Functional Unit 3. Bounded truncation contract

- [x] projection을 소비한 뒤 node cap으로 해당 projection 대부분을 버리는 silent skip을 재현하는 테스트를 작성한다.
- [x] 한 projection을 부분 반환하지 않도록 page가 cap을 초과하면 invalid-input으로 거부한다.
- [x] candidate count와 next cursor가 실제 소비 범위를 설명한다.

## 5. Architecture Notes

- [x] cursor/page 결정은 graph query usecase와 `WorkspaceGraphProjectionReader` 계약에서 수행한다.
- [x] filesystem 순회는 durable adapter에만 남긴다.
- [x] desktop DTO는 usecase output을 직렬화할 뿐 pagination 규칙을 재구현하지 않는다.
- [x] Canvas merge는 core graph identity와 base freshness revision을 보존한다.

## 6. Configuration Rules

- [x] 외부 설정을 추가하지 않는다.
- [x] 모든 limit은 request에서 명시적으로 전달하고 usecase에서 검증한다.
- [x] 환경 값 재조회나 런타임 config 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 성공 page별 로그는 추가하지 않는다. query 실패는 기존 stable error 응답을 사용한다.

### Field Debug Log

- [x] 추가하지 않는다. 향후 필요 시 cursor 존재 여부와 반환 count만 허용한다.

### Development Log

- [x] 테스트 fixture의 center identity와 count만 사용하며 production 기본 경로에 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새로운 상태머신은 필요하지 않다. cursor query는 순수한 `Request -> Page | Failure` 전이다.
- [x] UI loading state는 이 태스크에서 변경하지 않는다.

## 9. TDD Plan

- [x] Canvas relation이 첫 page에 포함된 2-page desktop test를 먼저 작성한다.
- [x] 작은 node cap으로 projection이 조용히 건너뛰는 실패 테스트를 먼저 작성한다.
- [x] 최소 cursor/consumption 계약을 구현한 뒤 usecase, adapter, desktop 회귀를 실행한다.

## 10. Implementation Checklist

- [x] 실패 테스트를 확인한다.
- [x] page consumption과 continuation 규칙을 최소 변경으로 구현한다.
- [x] endpoint integrity와 stable error mapping을 검증한다.
- [x] targeted tests와 형식 검사를 실행한다.

## 11. Validation Checklist

- [x] page 1과 page 2 center 집합이 겹치지 않는다.
- [x] 두 page 합집합이 seeded projection center 전체와 같다.
- [x] Canvas relation은 owning center page에서만 합성된다.
- [x] dangling edge가 반환되지 않는다.
- [x] internal cursor는 표시 label로 사용되지 않는다.
- [x] 외부 I/O는 adapter 경계에만 있다.

## 12. Completion Report

- [x] malformed cursor와 node-cap silent skip 테스트가 먼저 실패했다. cursor를 `DocumentId` 규칙으로 검증하고 page 전체 unique node/edge가 cap에 들어올 때만 성공하도록 변경했다.
- [x] global/local/permission graph usecase 9개, desktop Canvas/global/local graph 17개, durable/composite pagination 3개가 통과했다. 남은 Phase 4 핵심은 current revision 대비 freshness 판정과 표준-profile p95 300ms 증거다.

## 13. Next Task Decision Hook

- [x] Phase 4의 revision freshness와 표준-profile performance 차이를 평가했다.
- [x] `task028.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] 기존 cursor를 호환 가능하게 해석할 수 없다.
- [ ] node 단위 continuation을 위해 durable schema 변경이 필수다.
- [ ] pagination 계약 변경이 현재 UI와 호환되지 않는다.
