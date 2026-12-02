# Task 004. 그래프 safe display-query 계약을 local/global 경로에 적용한다

## 1. Task Purpose
- [x] graph node가 recent document UI projection 없이 안전한 표시 정보를 제공하게 한다.
- [x] `plan.md` Phase 0 graph journey의 선행 결함과 Phase 4 safe display truth 일부를 해결한다.
- [x] 완료 후 local/global presenter는 graph query DTO만으로 문서 제목과 이동 가능 여부를 표시한다.

## 2. Current Context
- [x] Task 002는 attachment same-profile restart evidence를 통과했다.
- [x] Task 003은 graph DTO가 id/kind만 반환하고 UI가 `recentDocuments`로 제목을 보충함을 확인했다.
- [x] 실제 link fixture 변경은 safe-label 계약 없이 검증할 수 없어 되돌렸다.
- [x] document current repository는 graph runtime과 같은 app-data root에서 title/path를 조회할 수 있다.

## 3. Scope
### Included
- [x] client/native graph node DTO에 safe label, breadcrumb, availability, navigation capability를 추가한다.
- [x] local/global graph runtime adapter가 document current projection으로 표시 데이터를 조립한다.
- [x] graph presenter와 route UI에서 recent-document label dependency를 제거한다.
### Excluded
- [x] attachment/external/unresolved node의 상세 metadata resolver는 구현하지 않는다.
- [x] renderer/layout 교체와 visual styling은 하지 않는다.
- [x] cursor, depth, direction semantics는 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1. Safe display DTO
- [x] 입력은 graph node identity/kind와 경계 resolver 결과다.
- [x] 출력은 `label`, `breadcrumbLabel`, `availability`, `canNavigate`가 포함된 immutable node DTO다.
- [x] document가 존재하면 first-line derived title과 safe path category를 반환한다.
- [x] 누락/corrupt document는 kind별 fallback과 unavailable 상태를 반환하고 raw error/path를 노출하지 않는다.
### Functional Unit 2. Local/global adapter resolution
- [x] 두 runtime은 동일한 private resolver를 사용한다.
- [x] repository access는 native adapter 경계에만 둔다.
- [x] workspace scope와 node identity를 검증한다.
- [x] node 하나의 resolution 실패가 raw storage error를 직렬화하지 않는다.
### Functional Unit 3. Presenter migration
- [x] presenter는 DTO의 safe fields만 소비한다.
- [x] `homeModel.recentDocuments`를 graph label source로 전달하지 않는다.
- [x] missing/unavailable node는 한국어 fallback과 navigation disabled 상태를 유지한다.
- [x] local/global route 렌더 계약을 같은 테스트로 검증한다.

## 5. Architecture Notes
- [ ] domain graph identity에는 title/path를 추가하지 않는다.
- [ ] display projection 조립은 native adapter/query presentation 경계에서 수행한다.
- [ ] usecase/domain은 React, Tauri DTO, filesystem에 의존하지 않는다.
- [ ] repository concrete type은 runtime composition 내부에만 둔다.
- [ ] DTO 변경은 additive serialization change로 유지한다.
- [ ] 향후 resolver port/usecase 추출이 가능하도록 resolution 함수를 분리한다.

## 6. Configuration Rules
- [ ] app-data root는 runtime constructor에서 한 번만 받는다.
- [ ] 환경 변수나 외부 config를 추가하지 않는다.
- [ ] resolution limit은 기존 bounded graph output을 그대로 따른다.
- [ ] runtime 중 경로나 policy를 변경하지 않는다.
- [ ] 테스트는 temp root와 명시적 fixture를 사용한다.
- [ ] 전역 resolver/repository singleton을 만들지 않는다.

## 7. Logging Requirements
### Product Log
- [ ] 새 성공 로그를 추가하지 않는다.
- [ ] raw title/path/body를 기록하지 않는다.
- [ ] query failure는 기존 stable code를 유지한다.
### Field Debug Log
- [ ] 추가하지 않고 기본 비활성을 유지한다.
- [ ] node title이나 identity dump를 만들지 않는다.
### Development Log
- [ ] test fixture title/path는 테스트 assertion에만 사용한다.
- [ ] production bundle에 resolver dump를 포함하지 않는다.

## 8. State Machine Requirements
- [ ] 새 장기 절차가 아니므로 별도 상태머신은 추가하지 않는다.
- [ ] 기존 graph query `Loading -> Ready|Empty|Stale|Failed`를 유지한다.
- [ ] unavailable display resolution은 query terminal failure가 아니라 node availability로 표현한다.
- [ ] storage-wide query failure만 기존 Failed 전이를 사용한다.

## 9. TDD Plan
- [ ] node DTO에 safe fields가 없어 실패하는 client/native contract 테스트를 먼저 작성한다.
- [ ] local/global runtime이 current document title/breadcrumb를 반환하는 테스트를 작성한다.
- [ ] missing document가 internal id를 label로 노출하지 않는 테스트를 작성한다.
- [ ] presenter가 references 없이 DTO label을 사용하는 테스트를 작성한다.
- [ ] UI source에서 recentDocuments graph mapping이 제거됐는지 behavior test로 검증한다.
- [ ] repository는 temp local adapter 또는 test double로 대체한다.
- [ ] malformed response와 unavailable navigation을 테스트한다.
- [ ] 최소 additive DTO와 mapper를 구현한다.
- [ ] 테스트 통과 후 중복 local/global mapping을 정리한다.

## 10. Implementation Checklist
- [x] RED contract tests를 작성하고 실패를 확인한다.
- [x] client node view를 additive 확장한다.
- [x] native safe display resolver와 DTO mapping을 구현한다.
- [x] local/global runtime constructor에 resolver root를 명시적으로 전달한다.
- [x] presenter/UI를 DTO truth로 전환한다.
- [x] recentDocuments graph label dependency를 제거한다.
- [x] focused TS/Rust 테스트를 실행한다.
- [x] packaged attachment 기준선을 재실행한다.

## 11. Validation Checklist
- [x] document graph node label은 current document의 derived title이다.
- [x] breadcrumb는 전체 파일 경로/파일명을 노출하지 않는다.
- [x] missing node label에 internal id가 나타나지 않는다.
- [x] local/global response shape가 일치한다.
- [x] domain/usecase에 filesystem/framework 의존이 없다.
- [x] runtime 환경 재조회나 전역 상태가 없다.
- [x] graph UI가 home recent projection 없이 렌더된다.
- [x] 기존 attachment restart evidence가 계속 통과한다.

## 12. Completion Report
- [x] 변경: client graph view, local/global native DTO/runtime, local/global transport validator, graph presenter와 route 렌더를 safe display truth로 전환했다.
- [x] RED: `graph_display_presenter_tests.ts` 2개가 기존 references 인자 의존으로 실패함을 확인했다. GREEN: 관련 TypeScript 36개와 Rust local/global runtime 6개가 통과했다.
- [x] local/global 모두 current repository의 first-line derived title, 파일명을 제외한 breadcrumb, availability와 navigation capability를 반환한다.
- [x] attachment/external/unresolved node는 현재 안전한 kind fallback만 제공한다. 상세 metadata resolver는 Phase 4 후속 작업으로 남긴다.
- [x] 새 앱 번들에서 packaged attachment same-profile restart smoke가 통과했으므로 Task 003 real link journey를 Task 005로 재개한다.

## 13. Next Task Decision Hook
- [x] `plan.md` 목표는 아직 달성되지 않았다.
- [x] Task 003 graph journey의 선행 결함이 해소되어 재개 가능함을 확인했다.
- [x] 다음 task를 실제 문서 2개 저장, local/global DOM 검증, 구조화 evidence의 3개 기능 단위로 제한한다.
- [x] 테스트와 검증 및 `AGENTS.md` 준수를 확인했다.
- [x] 다음 연속 번호 `task005.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] first-line title을 current repository에서 안전하게 얻을 수 없으면 보고한다.
- [ ] additive DTO가 기존 transport compatibility를 깨뜨리면 versioning 결정을 요청한다.
- [ ] global graph node workspace scope를 안전하게 resolve할 수 없으면 보고한다.
- [ ] graph query마다 unbounded document scan이 필요하면 중지하고 projection 설계를 변경한다.
