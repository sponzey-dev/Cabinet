# Task 047. 복원 후 여섯 사용자 표면 데이터 수렴

## 1. Task Purpose
- [x] 실제 packaged app 복원 완료 뒤 Home, Document, Search, Graph, Canvas, Assets가 같은 current data를 표시하는지 검증한다.
- [x] command의 `Completed` 응답만으로 복원을 완료 처리하지 않고 사용자 표면 durable readback으로 Phase 7 exit gate를 닫는다.
- [x] 일반 UI에 document/asset/package 내부 ID나 filesystem 경로를 노출하지 않는다.

## 2. Current Context
- [x] Task 044 package smoke는 Document, Canvas, Assets와 process restart를 확인한다.
- [x] Graph 관계는 복원 전 별도 검증되지만 복원 직후 projection rebuild 결과를 다시 읽지 않는다.
- [x] Home recent/current와 topbar Search 결과도 복원 직후 검증되지 않는다.

## 3. Scope
### Included
- [x] restore 완료 뒤 Home의 실제 문서 entry와 제목을 확인한다.
- [x] topbar Search로 복원된 문서를 검색하고 결과에서 동일 문서를 연다.
- [x] Graph의 문서 관계/attachment 관계와 기존 Canvas/Assets readback을 같은 journey에서 확인한다.
### Excluded
- [x] Search sidebar 메뉴를 다시 추가하지 않는다.
- [x] 새 smoke/test 스크립트를 만들지 않는다.
- [x] 다른 OS와 서버형 제품을 검증하지 않는다.

## 4. Functional Units
### Functional Unit 1. Home/Document/Search
- [x] Home은 복원된 첫 줄 제목으로 문서를 표시한다.
- [x] Document reopen은 body/title와 attachment association을 읽는다.
- [x] topbar Search는 복원된 본문/제목 query 결과를 300ms 목표 경로로 반환한다.
### Functional Unit 2. Graph convergence
- [x] local/global Graph에서 복원된 document link edge가 존재한다.
- [x] attachment relation과 사용자 친화 label이 유지된다.
- [x] projection generation/readiness를 기다린 뒤 판정한다.
### Functional Unit 3. Canvas/Assets와 restart
- [x] Canvas revision, document/attachment node가 유지된다.
- [x] Assets detail의 linked document와 reference count가 유지된다.
- [x] 별도 process restart marker가 같은 profile에서 통과한다.

## 5. Architecture Notes
- [x] package smoke는 실제 controller/transport/native adapter를 우회하지 않는다.
- [x] 사용자 surface selector는 stable action/observation contract만 사용한다.
- [x] 내부 identity는 DOM selector에 사용할 수 있으나 text/aria/stdout에는 출력하지 않는다.

## 6. Configuration Rules
- [x] isolated profile은 process 시작 시 한 번만 전달한다.
- [x] 새 환경 변수와 외부 설정은 추가하지 않는다.

## 7. Logging Requirements
- [x] stdout은 stable count/boolean/marker만 기록한다.
- [x] 원문 본문, 파일명, 절대 경로, package ID를 추가하지 않는다.

## 8. State Machine Requirements
- [x] restore completed 뒤 표면 검증 순서를 explicit smoke state/readback count로 유지한다.
- [x] 한 표면이라도 실패하면 report state는 `Failed`이며 passed marker를 출력하지 않는다.

## 9. TDD Plan
- [x] 복원 convergence surface sequence contract test를 먼저 작성한다.
- [x] 누락 Home/Search/Graph readback을 추가해 smoke source/DOM contract를 통과시킨다.
- [x] current bundle build와 direct package initial/restart를 실행한다.

## 10. Implementation Checklist
- [x] 테스트를 먼저 추가하고 RED를 확인한다.
- [x] 기존 `runBackupRestoreWorkflow`와 공통 Document topbar 검색 경계를 최소 변경한다.
- [x] Home/Search/Graph/Canvas/Assets generation wait를 재사용한다.
- [x] action/readback count를 실제 값에 맞게 갱신한다.
- [x] bundle relink와 marker fail-closed 검증을 수행한다.

## 11. Validation Checklist
- [x] 여섯 표면이 동일한 복원 data를 읽는다.
- [x] Graph/Search가 stale projection을 읽지 않는다.
- [x] p95 300ms 목표와 error 0을 유지한다.
- [x] initial/restart가 모두 통과한다.
- [x] 사용자 UI/stdout에 내부 ID/경로가 추가되지 않는다.

## 12. Completion Report
- [x] `runBackupRestoreWorkflow`에 Home, Document, topbar Search, local/global Graph, Canvas와 Assets 순서의 durable readback을 추가했다.
- [x] Document custom topbar에도 공통 검색 action을 제공하고 960px 저장 버튼 clipping을 수정했다.
- [x] 새 restore failure stage를 Rust DTO/error code와 동기화해 실패 보고 역직렬화가 앱을 열린 채 두지 않게 했다.
- [x] 시각 캡처 native child와 collection port에 bounded timeout을 추가하고 timeout 시 자식 프로세스를 종료한다.
- [x] focused TypeScript 58개, Rust restore failure contract 1개와 bounded child unit 2개가 통과했다.
- [x] 실제 package initial 결과는 `sample_count=200`, `p95_ms=34`, `error_count=0`, `action_count=135`, `durable_readback_count=61`, visual viewport 30개와 renderer 10개다.
- [x] 같은 profile restart에서 attachment와 Canvas text readback, `error_count=0`을 확인했다.
- [x] Phase 7 exit gate는 충족했으며 남은 목표는 Phase 8 current-fingerprint requirement evidence와 최종 release gate다.

## 13. Next Task Decision Hook
- [x] Phase 7의 catalog/restore/recovery/convergence가 닫혔으므로 Phase 8 requirement-evidence 계약을 다음 우선순위로 선택한다.
- [x] plan 최종 목표에 아직 도달하지 않아 Task 048을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] 실제 package에서 한 표면이 복원 data와 수렴하지 않는다.
- [ ] projection rebuild가 유한 시간 안에 완료되지 않는다.
- [ ] smoke가 사용자 데이터나 내부 identity를 노출한다.
