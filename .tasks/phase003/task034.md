# Task 034. 첨부 메뉴 파일별 진행과 복구 동작

## 1. Task Purpose
- [x] 독립 첨부 메뉴에서 다중 파일 import의 개별 진행, 완료, 실패와 복구 필요 상태를 표시한다.
- [x] `.tasks/plan.md`의 `ASSET-009`~`ASSET-011`과 Phase 6 partial success/retry/cancel/repair 목표에 기여한다.
- [x] 문서 inspector와 첨부 메뉴가 같은 operation presentation 계약을 사용하게 한다.

## 2. Current Context
- [x] controller는 파일별 `AttachmentFileSnapshot`과 cancel/repair usecase 연결을 이미 가진다.
- [x] 문서 inspector는 파일별 상태를 표시하지만 독립 첨부 메뉴는 generic 성공/실패 문구만 표시한다.
- [x] 한 파일 실패 후 성공한 파일이 저장되더라도 첨부 메뉴에서는 어느 파일이 완료되었는지 확인할 수 없다.
- [x] opaque picker handle은 저장하지 않으므로 실패 파일 재시도는 같은 operation 자동 재생이 아니라 새 파일 선택으로 표현해야 한다.

## 3. Scope
### Included
- [x] 파일별 operation list presentation을 두 첨부 UI가 공유하도록 정리한다.
- [x] 독립 첨부 메뉴에 partial success, active operation cancel, recovery-required repair를 연결한다.
- [x] failed/conflict 새 시도 action의 의미를 `파일 다시 선택`으로 명확히 표시한다.
### Excluded
- [x] opaque picker handle을 저장하거나 자동 재사용하지 않는다.
- [x] native attachment state machine과 object storage 구현을 변경하지 않는다.
- [x] asset 원본 삭제 기능을 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. 공유 파일별 상태 presentation
- [x] 입력은 `DesktopAssetSurfaceSnapshot.importOperations`와 cancel/repair/new-attempt callbacks다.
- [x] 출력은 파일명, 안전한 단계 label, progress와 가능한 action만 포함한 bounded list다.
- [x] 내부 operation ID와 error code는 visible text에 표시하지 않는다.
- [x] 완료 파일과 실패 파일을 동시에 유지해 partial success를 숨기지 않는다.

### Functional Unit 2. 취소와 새 시도
- [x] 현재 `importOperationId`와 일치하고 `canCancel`인 한 파일에만 취소 action을 표시한다.
- [x] failed 또는 conflict는 자동 재생 대신 picker를 다시 여는 `파일 다시 선택` action을 표시한다.
- [x] picker cancel과 operation cancel의 기존 terminal 의미를 합치지 않는다.

### Functional Unit 3. 복구 연결
- [x] `canRepair` 파일에는 exact operation ID를 callback으로 전달하는 복구 action을 표시한다.
- [x] Assets route callback은 기존 `repairDesktopAttachmentProjection` 경계를 사용한다.
- [x] 복구 progress와 readback 결과가 같은 snapshot에 반영되는 generation/document guard를 유지한다.

## 5. Architecture Notes
- [x] presentation 공유 정리는 React adapter 계층에만 적용한다.
- [x] 상태 해석은 기존 pure `AttachmentFileSnapshot`을 사용하고 native wire state를 UI에서 다시 해석하지 않는다.
- [x] cancel/repair I/O는 desktop composition에서 기존 port/usecase를 호출한다.
- [x] React가 filesystem, object store나 환경 설정에 접근하지 않는다.
- [x] 내부 identity는 callback closure에만 사용하고 visible copy에 포함하지 않는다.

## 6. Configuration Rules
- [x] 새 환경 변수와 설정 파일을 추가하지 않는다.
- [x] 기존 import readback/operation policy를 변경하지 않는다.
- [x] 런타임 중간 설정 변경이나 숨겨진 설정 조회를 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 파일명, operation ID, 원문과 raw path를 기록하지 않는다.
- [x] 이 UI 연결을 위해 Product Log를 추가하지 않는다.
### Field Debug Log
- [x] 별도 Field Debug Log를 추가하지 않는다.
### Development Log
- [x] console 출력을 추가하지 않고 interaction test로 callback identity를 검증한다.
- [x] Development Log를 프로덕션 bundle에 포함하지 않는다.

## 8. State Machine Requirements
- [x] `AttachmentFileSnapshot`의 명시적 stage와 capability를 그대로 사용한다.
- [x] partial success를 하나의 `hasError` boolean으로 축약하지 않는다.
- [x] cancel은 현재 cancellable operation, repair는 exact recovery operation에만 허용한다.
- [x] terminal operation의 action이 다시 나타나지 않는지 테스트한다.

## 9. TDD Plan
- [x] Assets render test가 completed/failed/recovery operation을 동시에 표시하도록 먼저 실패시킨다.
- [x] interaction test가 cancel, new picker attempt와 exact repair operation callback을 먼저 요구한다.
- [x] 문서 inspector 회귀 테스트로 공유 presentation 추출이 동작을 바꾸지 않았는지 검증한다.
- [x] action manifest 양방향 coverage를 먼저 실패시키고 새 action을 분류한다.
- [x] 최소 구현 후 asset/authoring/action/package focused suite와 bundle build를 실행한다.

## 10. Implementation Checklist
- [x] 실패하는 render와 interaction test를 먼저 작성한다.
- [x] operation list를 공유 가능한 React presentation 함수로 정리한다.
- [x] 독립 첨부 메뉴에 공유 operation list를 렌더한다.
- [x] cancel/new-attempt/repair callbacks를 desktop composition에 연결한다.
- [x] literal action을 unified action manifest에 등록한다.
- [x] 사용자 copy와 민감 정보 노출을 검증한다.
- [x] 관련 테스트와 bundle build를 실행한다.

## 11. Validation Checklist
- [x] completed와 failed 파일이 한 화면에 동시에 유지된다.
- [x] cancellable 파일 하나에만 cancel action이 표시된다.
- [x] recovery action은 exact operation을 전달한다.
- [x] operation ID, error code와 raw path가 visible text에 없다.
- [x] 도메인/유스케이스 의존 방향과 기존 native boundary를 우회하지 않는다.
- [x] 환경 설정 재조회와 전역 상태를 추가하지 않는다.
- [x] 문서 inspector의 기존 첨부 동작이 회귀하지 않는다.

## 12. Completion Report
- [x] 변경 파일과 presentation/action 연결을 기록한다.
- [x] 실패 테스트와 통과 테스트 결과를 기록한다.
- [x] partial success, cancel, new attempt와 repair 검증 결과를 기록한다.
- [x] 남은 Phase 6 목표를 기록한다.

- 문서 inspector의 파일별 operation renderer를 action/callback 설정을 받는 `createAttachmentOperationListElement`로 정리하고 독립 첨부 메뉴에서 재사용했다.
- completed, active, failed와 recovery-required 파일을 한 bounded list에 유지하고 file stage와 progress를 동일한 presenter DTO에서 렌더한다.
- active `importOperationId`와 일치하는 cancellable 파일 하나에만 `cancel-asset-import`를 표시한다.
- failed/conflict operation은 opaque handle 자동 재생으로 오해되지 않도록 `파일 다시 선택`으로 표시하고 native picker import callback을 호출한다.
- recovery-required operation은 `repair-asset-import`로 exact operation identity를 callback에 전달하고 기존 `repairDesktopAttachmentProjection` 경계에 연결했다.
- visible markup에는 operation identity, stable error code와 raw path가 없음을 interaction test로 확인했다.
- 실패 테스트에서 독립 첨부 메뉴가 operation 목록과 action을 렌더하지 않는 상태를 확인한 뒤 구현했다.
- React authoring/assets/action suite 73건과 controller/presenter/package suite 53건, 총 126건이 통과했고 desktop asset bundle 생성도 통과했다.
- `ASSET-009`~`ASSET-011`의 per-file stage, partial success, cancel/repair와 readback presentation은 충족했다. 남은 Phase 6 핵심은 linked document title convergence, shared reference integrity와 실제 package cross-menu readback이다.

## 13. Next Task Decision Hook
- [x] Phase 6 완료 기준과 현재 결과를 대조한다.
- [x] 미완료면 linked document title convergence와 cross-menu reference integrity를 task035 후보로 평가한다.
- [x] 가장 작은 2~3개 기능 단위의 다음 태스크를 생성해 즉시 실행한다.

## 14. Stop Conditions
- [ ] operation 재시도 의미가 opaque picker 보안 계약과 충돌한다.
- [ ] 기존 dirty 변경과 충돌해 shared presentation 추출을 분리할 수 없다.
- [ ] 관련 native/client 테스트 환경이 없어 action 완료를 검증할 수 없다.
