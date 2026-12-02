# Task 005. 실제 Wikilink의 local/global topology 증거를 완성한다

## 1. Task Purpose
- [x] clean packaged profile에서 두 문서를 실제 UI로 저장하고 Wikilink projection을 검증한다.
- [x] `.tasks/plan.md` Phase 0의 첫 graph journey와 Phase 4 authoritative relation 기준에 기여한다.
- [x] 완료 후 route-ready/action-count만으로 graph 성공을 보고할 수 없고 local/global edge와 safe label이 각각 필요하다.

## 2. Current Context
- [ ] Task 004에서 local/global graph DTO가 current document의 safe title, breadcrumb, availability, navigation capability를 제공하게 됐다.
- [ ] graph presenter는 더 이상 `recentDocuments`로 라벨을 보충하지 않는다.
- [ ] 기존 packaged workflow는 문서 하나의 graph controls만 조작하고 실제 두 문서 관계를 검증하지 않는다.
- [ ] graph projection은 저장 usecase가 생성한 work를 통해 갱신되어야 하며 smoke fixture가 graph store를 직접 쓰면 안 된다.

## 3. Scope
### Included
- [x] target 문서와 source 문서를 create/edit/save UI 흐름으로 생성하고 source에 `[[target title]]`을 저장한다.
- [x] local/global graph DOM에서 두 safe title과 source-target edge를 각각 검증한다.
- [x] UI report, native validator, external runner에 독립적인 topology evidence marker를 추가한다.
### Excluded
- [ ] graph layout/renderer를 교체하지 않는다.
- [ ] attachment, external, unresolved, canvas relation 전체를 한 번에 증명하지 않는다.
- [ ] 제품 런타임에 test-only 문서 생성 분기나 graph 직접 쓰기를 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. 실제 linked-document fixture
- [ ] 입력은 clean profile의 `new-document`, CodeMirror edit, save shortcut이다.
- [ ] 출력은 target/source 두 current revision과 source body의 Wikilink다.
- [ ] 각 save 뒤 persisted revision 일치와 home reopen을 확인한다.
- [ ] target save 전 source link save, 저장 완료 전 graph query는 실패 조건이다.
### Functional Unit 2. local/global DOM truth
- [ ] local 입력은 source 중심 bounded query이고 global 입력은 active workspace bounded query다.
- [ ] 출력은 두 safe title을 가진 node와 source-target `document_link` edge다.
- [ ] DOM에는 내부 ID를 사용자 라벨로 표시하지 않고 두 document node 모두 navigation-capable이어야 한다.
- [ ] projection stale이면 bounded repair/retry를 거치고 timeout 또는 edge 누락은 stable stage failure가 된다.
### Functional Unit 3. 구조화된 evidence
- [ ] report에 fixture saved, local edge, global edge, safe labels marker를 분리한다.
- [ ] native와 runner는 네 marker를 각각 요구한다.
- [ ] aggregate action/node/readback count가 marker를 대신하지 못하는 음성 테스트를 둔다.
- [ ] stdout/report에는 title, body, path, document/node identity를 기록하지 않는다.

## 5. Architecture Notes
- [ ] document mutation은 기존 authoring transport/usecase만 사용한다.
- [ ] graph read는 기존 local/global query controller와 native adapters만 사용한다.
- [ ] smoke는 graph projection/store 파일을 직접 읽거나 쓰지 않는다.
- [ ] evidence state와 selectors는 packaged test adapter에만 둔다.
- [ ] domain/usecase는 DOM, Tauri, fixture 문자열에 의존하지 않는다.
- [ ] local/global safe DTO 계약은 Task 004 결과를 재사용한다.

## 6. Configuration Rules
- [ ] clean profile root와 Initial stage는 bootstrap에서 한 번만 받는다.
- [ ] query bounds와 timeout은 immutable smoke options로 전달한다.
- [ ] 환경 변수를 중간에 읽거나 변경하지 않는다.
- [ ] 외부 설정 파일과 신규 runtime dependency를 추가하지 않는다.
- [ ] fixture title/body는 test adapter 상수이며 제품 설정이 아니다.
- [ ] 두 프로세스 attachment restart 기준선을 유지한다.

## 7. Logging Requirements
### Product Log
- [ ] terminal marker와 stable failure stage만 기록한다.
- [ ] title/body/path/internal identity를 기록하지 않는다.
- [ ] 기존 graph query failure/stale 로그 정책을 유지한다.
### Field Debug Log
- [ ] 추가하지 않고 기본 비활성을 유지한다.
- [ ] raw graph response dump를 만들지 않는다.
- [ ] 활성화 범위/만료 없는 debug 기능을 추가하지 않는다.
### Development Log
- [ ] 단위 테스트에서 상태와 marker 이름만 출력한다.
- [ ] production default bundle에 상세 fixture dump를 포함하지 않는다.
- [ ] 실패 artifact는 non-sensitive stage code만 포함한다.

## 8. State Machine Requirements
- [ ] evidence flow를 `TargetSaving -> SourceSaving -> ProjectionWaiting -> LocalVerifying -> GlobalVerifying -> Verified | Failed`로 표현한다.
- [ ] 순서를 건너뛰는 이벤트를 거부한다.
- [ ] stale/repairing graph는 projection waiting 상태에서만 retry한다.
- [ ] local verification 전 global verified marker를 만들지 않는다.
- [ ] timeout, missing edge, unsafe label을 Failed로 전이한다.
- [ ] 전이 함수는 I/O 없이 단위 테스트한다.

## 9. TDD Plan
- [ ] 네 topology marker가 없는 기존 valid report를 실패시키는 native/runner 테스트를 먼저 작성한다.
- [ ] aggregate count가 높아도 개별 marker 누락을 거부하는 테스트를 작성한다.
- [ ] fixture/evidence 상태의 정상 및 invalid transition 테스트를 작성한다.
- [ ] source/target node와 edge selector가 모두 필요한 UI helper 테스트를 작성한다.
- [ ] local만 성공하거나 label이 누락된 실패 케이스를 작성한다.
- [ ] invoke/document/delay를 테스트 더블로 대체한다.
- [ ] 최소 구현 후 기존 attachment restart 및 전체 packaged journey를 실행한다.
- [ ] GREEN 후 중복 selector와 stage mapping만 정리한다.

## 10. Implementation Checklist
- [x] report validator RED 테스트를 작성하고 실패를 확인한다.
- [x] graph evidence state transition RED 테스트를 작성한다.
- [x] target/source UI save fixture를 구현한다.
- [x] local graph safe nodes/edge 검증을 구현한다.
- [x] global graph safe nodes/edge 검증을 구현한다.
- [x] report/native/runner marker 계약을 구현한다.
- [x] focused TS/Rust 테스트를 실행한다.
- [x] 새 bundle에서 packaged UI smoke를 실행한다.

## 11. Validation Checklist
- [x] 두 문서는 UI authoring 경계를 통해 저장된다.
- [x] local/global edge는 durable projection query 결과다.
- [x] safe labels는 graph DTO truth이고 recent projection fallback이 아니다.
- [x] 내부 ID/경로/본문이 사용자 라벨이나 evidence 로그에 노출되지 않는다.
- [x] graph store 직접 fixture write가 없다.
- [x] config/environment 정책을 위반하지 않는다.
- [x] 상태 전이와 실패 stage가 테스트된다.
- [x] 기존 attachment restart smoke가 계속 통과한다.

## 12. Completion Report
- [x] `packaged_ui_smoke.ts`, graph DOM edge 계약, native report/validator/main stdout, external runner와 각 테스트를 변경했다.
- [x] RED에서 aggregate 999 수치만 가진 report가 잘못 통과함을 재현했다. GREEN으로 TS 39개, native report/graph 30개를 통과했다.
- [x] 새 bundle의 실제 Initial과 same-profile restart 전체 여정이 통과했다: local/global edge와 safe labels marker 모두 true, action 113, durable readback 40, p95 14ms, error 0.
- [x] attachment/external/unresolved/canvas relation 전체, topology-aware layout, decorative document local map 제거, visual baseline은 남아 있다.
- [x] Phase 0의 다음 미검증 exit gate는 두 viewport screenshot/pixel evidence와 현재 decorative/circular topology 결함의 재현이다.

## 13. Next Task Decision Hook
- [x] `plan.md` 최종 목표는 아직 달성되지 않았다.
- [x] Phase 0 visual/local-map 결함 증거가 Phase 1 진입 전 우선임을 확인했다.
- [x] 다음 task를 viewport evidence, visual assertions, sanitized manifest의 3개 기능 단위로 제한한다.
- [x] 테스트와 검증 및 `AGENTS.md` 준수를 확인했다.
- [x] 다음 연속 번호 `task006.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] 실제 save가 projection work를 만들지 않으면 projection ownership 결함을 보고한다.
- [ ] UI에서 source 중심 local query를 요청할 수 없으면 route 계약을 재설계하기 전에 보고한다.
- [ ] safe DOM edge endpoint를 검증할 수 없으면 renderer-neutral presentation 계약을 먼저 보강한다.
- [ ] 사용자 결정이 필요한 Wikilink 의미 규칙이 발견되면 중지한다.
- [ ] 테스트 환경에서 실제 앱 프로세스 검증이 불가능하면 중지한다.
