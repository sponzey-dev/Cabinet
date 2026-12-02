# Task 020. Graph node 안전 표시 projection

## 1. Task Purpose

- [x] local/global graph의 모든 node kind가 최근 문서 UI나 opaque identity 없이 안전한 표시 정보를 제공하게 한다.
- [x] `.tasks/plan.md` Phase 4의 safe display projection과 first-line title 규칙을 구현한다.
- [x] 완료 후 document, attachment, unresolved, external node가 동일 mapper에서 label/availability/navigation capability를 얻어야 한다.

## 2. Current Context

- [x] document node만 current document repository metadata에서 label과 breadcrumb를 얻는다.
- [x] attachment/unresolved/external node는 모두 generic fallback이라 실제 사용자가 대상을 구분할 수 없다.
- [x] document label은 body가 아닌 metadata title을 신뢰해 stale fixture나 projection 회귀를 숨길 수 있다.
- [x] local/global runtime은 mapper를 공유하지만 asset metadata dependency는 주입하지 않는다.

## 3. Scope

### Included

- [x] document label을 현재 revision body의 첫 물리 줄에서 파생한다.
- [x] attachment label/availability를 asset metadata에서 조회한다.
- [x] unresolved/external label을 안전하게 정제하고 local/global parity를 검증한다.

### Excluded

- [x] graph pagination/depth 알고리즘은 후속 태스크로 넘긴다.
- [x] renderer/layout/camera 상호작용은 Phase 5로 넘긴다.
- [x] attachment node 클릭 UI는 Phase 6에서 연결한다.

## 4. Functional Units

### Functional Unit 1

- [x] document input은 opaque document identity이고 output label은 current body 첫 줄에서 파생한다.
- [x] metadata title이 stale이어도 body title을 표시한다.
- [x] 문서가 없으면 내부 ID 대신 고정 missing label과 non-navigable capability를 반환한다.

### Functional Unit 2

- [x] attachment input은 opaque asset identity이고 output은 metadata file label과 availability다.
- [x] metadata가 없거나 identity가 잘못되면 고정 missing label을 반환한다.
- [x] asset hash와 저장 경로를 label/breadcrumb로 노출하지 않는다.

### Functional Unit 3

- [x] unresolved link는 사용자 링크 텍스트를 길이 제한 및 제어문자 제거 후 표시한다.
- [x] external link는 전체 URL/credential/query 대신 안전한 host 또는 고정 label만 표시한다.
- [x] local/global 응답이 같은 표시 규칙을 사용한다.

## 5. Architecture Notes

- [x] 표시 조합은 desktop adapter mapper에 두고 core graph identity를 변경하지 않는다.
- [x] document/asset 저장소 접근은 runtime 경계에 주입한다.
- [x] graph query usecase는 renderer 객체나 UI 최근 목록을 받지 않는다.
- [x] 내부 identity는 callback/edge 연결용 opaque key로만 유지한다.

## 6. Configuration Rules

- [x] 새 환경 설정을 추가하지 않는다.
- [x] 표시 문자열 길이 정책은 코드의 불변 경계값으로 제한한다.
- [x] 실행 중 설정 재조회나 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 표시 성공 로그는 추가하지 않으며 기존 graph query failure만 유지한다.

### Field Debug Log

- [x] title, filename, URL을 field log에 기록하지 않는다.

### Development Log

- [x] fixture 값은 테스트 assertion에서만 사용한다.

## 8. State Machine Requirements

- [x] 순수 display mapping이므로 새 상태머신은 필요하지 않다.
- [x] availability는 `available | missing`의 명시적 output으로 유지한다.

## 9. TDD Plan

- [x] stale metadata title과 다른 body 첫 줄을 가진 document node 테스트를 먼저 작성한다.
- [x] opaque asset hash와 metadata filename을 가진 attachment node 테스트를 먼저 작성한다.
- [x] unresolved/external 안전 label 및 missing fallback 테스트를 작성한다.
- [x] local/global runtime 테스트와 TypeScript transport/presenter 회귀를 실행한다.

## 10. Implementation Checklist

- [x] runtime에 asset metadata catalog를 composition한다.
- [x] shared graph node mapper를 node-kind별 순수 helper로 분해한다.
- [x] document body title 및 safe non-document label을 구현한다.
- [x] targeted/backend/frontend 계약 테스트를 실행한다.
- [x] 형식 검사와 `git diff --check`를 실행한다.

## 11. Validation Checklist

- [x] recentDocuments 없이 모든 visible node label이 결정된다.
- [x] document label은 첫 물리 줄 규칙을 따른다.
- [x] attachment hash/path가 표시 text에 노출되지 않는다.
- [x] missing node는 navigable로 표시되지 않는다.
- [x] local/global mapper 결과가 일치한다.
- [x] 외부 I/O는 adapter 경계에만 있다.

## 12. Completion Report

- [x] `DesktopKnowledgeGraphRuntime`과 global runtime에 asset metadata catalog를 조립하고 shared `graph_node_dto`를 document/attachment/unresolved/external 규칙으로 확장했다.
- [x] local graph 5개, global graph 3개, TypeScript transport/presenter 10개가 통과했으며 두 테스트 파일 rustfmt 검사와 `git diff --check`가 통과했다.
- [x] 남은 Phase 4 위험은 external/canvas relation writer provenance, dangling-edge query 검증, global cursor 안정성과 bounded query 성능이다.

## 13. Next Task Decision Hook

- [x] Phase 4 relation writer 입력과 dangling edge 검증을 대조한다.
- [x] 다음 최고 우선순위 하나를 `task021.md`로 생성한다.

## 14. Stop Conditions

- [ ] safe label에 durable schema 변경이 필요하다.
- [ ] 민감 정보를 노출하지 않고 표시값을 만들 수 없다.
- [ ] 테스트 환경이 없다.
