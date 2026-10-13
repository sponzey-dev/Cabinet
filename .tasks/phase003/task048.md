# Task 048. 현재 소스 요구사항 증거 계약과 fail-closed 집계

## 1. Task Purpose
- [x] `NAV/HOME/SEARCH/DOC/GRAPH/CANVAS/ASSET/BACKUP` 요구사항을 현재 source/app fingerprint의 검증 증거와 연결한다.
- [x] missing, stale, duplicate, failed와 contradictory evidence를 명시적으로 거부하는 Phase 8 집계 경계를 만든다.
- [x] Task 047 package 결과를 임의의 성공 문자열이 아니라 구조화된 evidence receipt로 표현한다.

## 2. Current Context
- [x] Task 047에서 Phase 7 여섯 표면 복원 수렴과 initial/restart package 검증이 통과했다.
- [x] 현재 visual receipt는 viewport/renderer count와 digest를 기록하지만 전체 requirement ID coverage를 계산하지 않는다.
- [x] 과거 phase evidence와 현재 source가 섞일 수 있으므로 current fingerprint 일치 검증이 먼저 필요하다.

## 3. Scope
### Included
- [x] framework-neutral evidence record/value validation을 정의한다.
- [x] requirement set별 exact coverage와 stale/duplicate/contradiction 집계를 구현한다.
- [x] package/visual/query receipt를 evidence record로 변환하는 desktop release adapter 계약을 정의한다.
### Excluded
- [x] 모든 requirement의 실제 receipt를 이 태스크 하나에서 생성하지 않는다.
- [x] 새 외부 설정 파일, release script와 서버형 evidence store를 만들지 않는다.
- [x] UI 기능 변경과 screenshot baseline 갱신은 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1. Evidence value contract
- [ ] 입력은 requirement ID, source/app fingerprint, journey 이름, fixture class/size, result, measured values와 stable failure code다.
- [ ] fingerprint와 requirement namespace가 malformed이면 record 생성을 거부한다.
- [ ] 사용자 원문, 절대 path와 내부 identity를 evidence payload에 허용하지 않는다.
### Functional Unit 2. Coverage aggregation
- [ ] expected requirement ID마다 current Passed evidence가 정확히 하나 있어야 한다.
- [ ] missing/stale/duplicate/Failed/Blocked/contradictory evidence count를 별도로 반환한다.
- [ ] 하나라도 0이 아니면 aggregate result는 Failed이며 completion marker를 만들지 않는다.
### Functional Unit 3. Desktop receipt mapping
- [ ] package initial/restart, visual viewport/renderer와 query budget 결과를 stable measured value로 매핑한다.
- [ ] exit code만으로 Passed를 만들지 않고 expected marker, error count, count와 percentile assertion을 요구한다.
- [ ] adapter는 제품 controller/usecase를 우회하지 않고 이미 검증된 receipt만 변환한다.

## 5. Architecture Notes
- [x] Evidence value/aggregation은 filesystem, React, Tauri와 process command에 의존하지 않는다.
- [x] 실제 command output/file read는 release adapter 경계에만 둔다.
- [x] dependency direction은 `release adapter -> evidence contract`로 유지한다.
- [x] evidence contract를 domain business rule과 사용자 workspace storage에 넣지 않는다.

## 6. Configuration Rules
- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] expected requirement catalog와 fingerprint는 함수의 명시적 입력으로 전달한다.
- [x] runtime 중간 fingerprint 교체와 global evidence registry를 금지한다.

## 7. Logging Requirements
- [x] Product Log는 변경하지 않는다.
- [x] Field Debug Log는 필요하지 않다.
- [x] Development/release receipt에는 namespace별 count, duration, fingerprint와 stable code만 기록한다.
- [x] title, body, query, filename, path, document/asset/package identity를 기록하지 않는다.

## 8. State Machine Requirements
- [ ] 집계 상태를 `Collecting -> Validating -> Passed | Failed`로 명시한다.
- [ ] `Passed` 이후 evidence를 추가하거나 fingerprint를 교체하지 않는다.
- [ ] validation failure는 missing/stale/duplicate/contradictory category를 안정적으로 보존한다.

## 9. TDD Plan
- [x] 정상 exact coverage와 각 실패 category 테스트를 먼저 작성한다.
- [x] exit code 0이지만 marker/count/error assertion이 틀린 receipt가 실패하는 테스트를 작성한다.
- [x] payload의 path/raw content/internal identity 필드가 거부되는 테스트를 작성한다.
- [x] 최소 contract/aggregator/mapper 구현 후 focused와 영향 범위 테스트를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 먼저 실행해 missing module RED를 기록한다.
- [x] evidence immutable types와 validator를 구현한다.
- [x] deterministic aggregation과 stable failure summary를 구현한다.
- [x] package/visual/query receipt mapper를 구현한다.
- [x] export boundary와 naming을 정리한다.
- [x] 전체 관련 TypeScript test와 desktop asset build를 실행한다.

## 11. Validation Checklist
- [x] current fingerprint 외 evidence가 completion에 기여하지 않는다.
- [x] exact duplicate와 상충 result가 모두 실패한다.
- [x] missing requirement가 명시적으로 보고된다.
- [x] 제품 원문/경로/내부 identity가 evidence에 포함되지 않는다.
- [x] contract는 외부 I/O 없이 test double로 검증된다.
- [x] 기능 변경과 release evidence 정리가 섞이지 않는다.

## 12. Completion Report
- [x] `requirement_evidence_contract.ts`에 139개 ordered catalog, safe immutable record와 exact-current aggregate를 구현했다.
- [x] `release_evidence_mapper.ts`가 package, visual, query receipt를 명시적 requirement record로 변환한다.
- [x] query mapper는 exit code 0만으로 통과하지 않고 marker/result/error/sample/p95 assertion을 모두 요구한다.
- [x] RED는 계약 모듈 부재로 확인했고 GREEN은 evidence 관련 TypeScript 19개와 desktop asset build로 확인했다.
- [x] 남은 Phase 8 gap은 current visible action 양방향 coverage, 전체 requirement receipt 생성, upgraded profile과 최종 release aggregate다.

## 13. Next Task Decision Hook
- [x] current action inventory focused test에서 실제 미분류 action 7개가 발견되어 양방향 coverage를 다음 우선순위로 선택했다.
- [x] plan 목표에 도달하지 않아 Task 049를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] requirement ID 전체 목록을 현재 문서에서 결정할 수 없다.
- [ ] 현재 source/app fingerprint를 결정적으로 생성할 수 없다.
- [ ] evidence에 사용자 원문이나 절대 경로가 필수라는 충돌이 생긴다.
