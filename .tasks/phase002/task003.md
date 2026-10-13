# Task 003. 실제 문서 링크에서 local/global topology safe-label 증거를 생성한다

## 1. Task Purpose

- [ ] real document save와 projection을 거친 링크가 local/global graph UI에 나타나는지 검증한다.
- [ ] `plan.md` Phase 0의 첫 graph failing journey와 `GRF-001`, `GRF-003`, `GRF-006` 증거 기반을 만든다.
- [ ] 완료 후 aggregate action count나 route-ready flag로 topology truth를 대체할 수 없다.

## 2. Current Context

- [ ] Task 001-002는 attachment import/current/document/restart 증거를 독립 marker와 두 프로세스로 완성했다.
- [ ] 현재 packaged graph workflow는 route와 controls를 조작하지만 실제 저장된 Wikilink edge와 safe display label을 요구하지 않는다.
- [ ] graph label이 recent document projection에 우연히 존재해도 현재 smoke는 이를 검출하지 못한다.
- [ ] Phase 0 exit gate는 실제 save -> projection -> local/global query를 요구한다.

## 3. Scope

### Included

- [ ] UI journey에서 target document와 source document를 저장하고 source body에 target Wikilink를 기록한다.
- [ ] local graph와 global graph에서 source-target document edge와 두 safe title을 사용자-facing DOM으로 검증한다.
- [ ] native report와 external runner에 local/global structured topology evidence를 추가하고 false/missing을 거부한다.

### Excluded

- [ ] graph renderer/layout dependency를 교체하지 않는다.
- [ ] attachment/unresolved/external/canvas edge 종류 전체는 후속 Phase 4 계약으로 넘긴다.
- [ ] screenshot baseline과 decorative local map 교체는 다음 Phase 0 task로 넘긴다.

## 4. Functional Units

### Functional Unit 1. Real linked-document fixture

- [ ] 입력은 clean profile에서 수행하는 document create/edit/save UI actions다.
- [ ] 출력은 `Packaged Workflow` source와 `Packaged Target` target의 durable current revisions다.
- [ ] source body는 `[[Packaged Target]]`을 포함하고 save durable readback을 완료해야 한다.
- [ ] repository 직접 fixture write, graph store 직접 write, report-only flag는 실패 조건이다.

### Functional Unit 2. Local/global topology UI readback

- [ ] 입력은 저장 후 projection worker가 처리한 active workspace graph query다.
- [ ] 출력은 local/global 각각의 source-target edge와 safe display title 확인이다.
- [ ] local query는 source 중심 bounded mode, global query는 workspace bounded mode를 사용한다.
- [ ] edge endpoint, safe label, navigation capability 중 하나라도 누락되면 안정적인 stage code로 실패한다.

### Functional Unit 3. Honest structured evidence

- [ ] report는 `graph_link_fixture_saved`, `graph_local_edge_verified`, `graph_global_edge_verified`, `graph_safe_labels_verified`를 분리한다.
- [ ] native validator와 runner는 네 marker를 각각 필수로 검증한다.
- [ ] action count, node count, route readiness, 기존 graph boolean으로 marker를 대신할 수 없다.
- [ ] evidence에는 document identity, body, title, path, graph node identity를 기록하지 않는다.

## 5. Architecture Notes

- [ ] 변경 계층은 packaged UI test adapter, report DTO/validator, external runner다.
- [ ] document save는 기존 authoring usecase/transport를 통하고 graph 조회는 기존 graph query adapter를 통한다.
- [ ] graph repository나 projection 파일을 UI에서 직접 읽지 않는다.
- [ ] safe title 검증은 사용자-facing presentation output만 읽는다.
- [ ] test fixture title 상수는 test adapter에만 두고 product domain에서 분기하지 않는다.
- [ ] native report는 비민감 boolean과 stable error code만 수신한다.

## 6. Configuration Rules

- [ ] clean profile root와 smoke stage는 bootstrap에서 한 번만 수신한다.
- [ ] graph query bounds는 기존 immutable defaults를 사용한다.
- [ ] 환경 변수, runtime feature mutation, 외부 config 파일을 추가하지 않는다.
- [ ] normal product mode에는 자동 document 생성 동작이 없다.
- [ ] 테스트는 invoke, document, delay를 명시적으로 주입한다.
- [ ] graph projection 대기 timeout은 smoke options의 bounded 값으로 전달한다.

## 7. Logging Requirements

### Product Log

- [ ] terminal stage marker와 stable error code만 stdout에 기록한다.
- [ ] document body/title/path/node identity를 기록하지 않는다.
- [ ] 기존 제품 graph query/stale 로그 정책은 변경하지 않는다.

### Field Debug Log

- [ ] 추가하지 않고 기본 비활성을 유지한다.
- [ ] graph query 원문이나 title을 진단 로그로 사용하지 않는다.
- [ ] 활성화 범위나 만료 없는 debug 경로를 만들지 않는다.
- [ ] packaged smoke를 Field Debug 활성화 수단으로 사용하지 않는다.

### Development Log

- [ ] synthetic report 테스트는 marker 이름과 stage code만 검증한다.
- [ ] fixture body와 title은 packaged test adapter 내부에서만 사용한다.
- [ ] production default bundle에 상세 graph dump를 추가하지 않는다.

## 8. State Machine Requirements

- [ ] graph evidence 순서를 `FixtureSaving -> ProjectionWaiting -> LocalVerifying -> GlobalVerifying -> Verified | Failed`로 표현한다.
- [ ] target save 성공 전 source link save를 금지한다.
- [ ] source durable readback 성공 전 graph 조회를 금지한다.
- [ ] local verification 성공 전 global verified marker를 생성하지 않는다.
- [ ] timeout, stale terminal, missing edge, unsafe/missing label을 Failed로 전이한다.
- [ ] 각 실패 stage는 stable non-sensitive error code를 가진다.
- [ ] 상태 순서와 invalid transition을 단위 테스트로 검증한다.

## 9. TDD Plan

- [ ] literal graph evidence flags가 없는 기존 valid report를 실패시키는 native/runner 테스트를 먼저 작성한다.
- [ ] aggregate counts가 커도 local/global marker 누락을 거부하는 테스트를 작성한다.
- [ ] real fixture helper가 target/source를 UI save 순서로 생성하는 테스트를 작성한다.
- [ ] local edge만 존재하고 global edge가 없는 실패 케이스를 작성한다.
- [ ] safe labels가 빠진 graph presentation 실패 케이스를 작성한다.
- [ ] invoke/document는 테스트 더블로 대체한다.
- [ ] 설정 전달과 timeout boundary를 테스트한다.
- [ ] stdout/error artifact에 민감 데이터가 없는지 테스트한다.
- [ ] graph evidence state transition을 테스트한다.
- [ ] 최소 fixture journey, DOM assertion, marker만 구현한다.
- [ ] 중복 selector와 report parsing은 테스트 통과 후 정리한다.

## 10. Implementation Checklist

- [ ] native/runner/UI failing tests를 먼저 추가하고 RED를 기록한다.
- [ ] target/source durable save fixture를 구현한다.
- [ ] source-target local graph edge/readable labels 검증을 구현한다.
- [ ] source-target global graph edge/readable labels 검증을 구현한다.
- [ ] report DTO, validator, runner, evidence artifact를 확장한다.
- [ ] graph query가 기존 boundary command를 사용하는지 확인한다.
- [ ] test profile/config가 명시적으로 전달되는지 확인한다.
- [ ] stable stage code 외 원문 로그가 없는지 확인한다.
- [ ] Tidy First 정리를 기능 변경과 구분한다.
- [ ] UI, runner, native와 real packaged journey를 실행한다.

## 11. Validation Checklist

- [ ] fixture는 실제 UI save와 durable current readback으로 생성된다.
- [ ] local/global 결과는 실제 projection query와 presentation DOM에서 확인된다.
- [ ] recent document title lookup이 graph safe-label source로 사용되지 않는다.
- [ ] graph store를 test fixture가 직접 쓰지 않는다.
- [ ] 도메인 계층은 UI/framework에 의존하지 않는다.
- [ ] config/environment는 runtime 중 재조회·변경되지 않는다.
- [ ] external I/O는 adapter boundary에만 있다.
- [ ] invoke와 process는 test double로 교체할 수 있다.
- [ ] 로그 3단계 정책을 위반하지 않는다.
- [ ] evidence flow는 명시적 state transition을 따른다.
- [ ] 기능 변경과 구조 정리는 분리된다.

## 12. Completion Report

- [x] graph renderer와 DTO 경계를 조사했고 `KnowledgeGraphNodeView`에는 safe label/breadcrumb가 없으며 `react_exploration_surfaces.ts`가 `homeModel.recentDocuments`로 제목을 보충함을 확인했다.
- [x] 실제 target/source UI save와 Wikilink를 추가하는 RED 시도에서 두 번째 문서 전환 경쟁 조건과 restart inspector 경쟁 조건을 재현했다. 미완성 graph 변경은 되돌렸고 attachment 기준선은 다시 GREEN으로 복구했다.
- [ ] real local/global safe-label graph journey는 DTO/조회 계약 부재로 완료하지 못했다.
- [x] 진단 중 profile path, document body/title/identity를 Product Log나 evidence artifact에 추가하지 않았고 bootstrap/config 경계를 변경하지 않았다.
- [x] attachment/unresolved/external/canvas edge와 visual baseline은 모두 남아 있으며 현재 circular layout과 recent-document label fallback을 완료 증거로 인정하지 않는다.
- [x] 후속 우선순위는 graph query output에 revision-tagged safe display data를 추가하고 local/global adapter·presenter가 동일 계약을 소비하게 하는 architecture task다.

## 13. Next Task Decision Hook

- [x] `plan.md` Phase 0과 최종 목표는 아직 달성되지 않았다.
- [x] visual baseline, decorative local map, circular layout, unavailable interactions가 남아 있다.
- [x] 실제 결과상 safe display-query contract가 graph journey보다 선행해야 한다.
- [x] 다음 작업은 DTO, local/global mapping, presenter의 3개 functional unit으로 제한해야 한다.
- [x] 계약·adapter·presentation 테스트와 real journey 재검증을 포함해야 한다.
- [x] safe display data를 usecase output으로 두는 방향은 `AGENTS.md` 의존성 원칙과 일치한다.
- [x] 다음 번호는 `task004.md`다.
- [ ] 필요하면 `task004.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] 실제 save가 graph projection work를 만들지 않으면 projection ownership을 재설계하기 전에 보고한다.
- [x] local/global query가 safe display label을 반환할 계약이 없어 Phase 4 graph display-query truth의 선행 여부를 재평가해야 한다.
- [ ] graph UI가 edge endpoint를 접근 가능한 방식으로 노출하지 않으면 renderer-neutral DTO task로 범위를 재설계한다.
- [ ] 테스트가 graph store 직접 write 없이는 구성되지 않으면 중지하고 경계 결함을 보고한다.
- [ ] 사용자 결정이 필요한 link semantics가 발견되면 중지한다.
