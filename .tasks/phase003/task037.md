# Task 037. Phase 6 실제 앱 첨부 왕복과 재시작 게이트

## 1. Task Purpose
- [ ] 현재 source와 bundled UI로 macOS 로컬 앱의 첨부 선택·import·상세·연결 해제·재시작 readback을 검증한다.
- [ ] `.tasks/plan.md` Phase 6의 실제 package와 cross-menu 완료 조건을 닫는다.
- [ ] 과거 fingerprint의 smoke 결과를 현재 변경의 증거로 재사용하지 않는다.

## 2. Current Context
- [ ] task033~036에서 scope/filter, 파일별 진행/복구, current linked title과 shared unlink restart를 완료했다.
- [ ] 사용자는 실제 실행 앱에서 파일 첨부 성공을 확인한 이력이 있다.
- [ ] 과거 smoke runner script는 사용자 요청에 따라 삭제됐으므로 새 검사용 script를 만들지 않는다.
- [ ] binary는 initial/restart isolated profile smoke mode를 직접 지원한다.

## 3. Scope
### Included
- [ ] desktop assets를 현재 source에서 다시 bundle한다.
- [ ] isolated profile에서 initial packaged UI journey를 직접 실행한다.
- [ ] 같은 profile의 별도 프로세스로 restart verification을 실행한다.
### Excluded
- [ ] 검사용 shell/mjs script를 다시 추가하지 않는다.
- [ ] Windows/Linux/Web/iOS/Android를 인증하지 않는다.
- [ ] 사용자의 실제 파일 선택 대화상자를 자동 조작하지 않는다.

## 4. Functional Units
### Functional Unit 1. Current bundle and initial journey
- [ ] 현재 UI bundle을 생성하고 실제 Tauri binary가 이를 로드한다.
- [ ] fixture 선택은 OS path를 webview에 노출하지 않고 native opaque handle 경계를 통과한다.
- [ ] import terminal은 document asset readback 뒤에만 성공한다.

### Functional Unit 2. Cross-menu readback
- [ ] Document와 Assets surface가 같은 association과 safe metadata를 표시한다.
- [ ] Graph/Canvas에 필요한 attachment projection readback이 성공한다.
- [ ] visible report에 path, bytes, operation/document/asset 내부 identity가 없다.

### Functional Unit 3. Process restart
- [ ] initial 프로세스를 종료한 뒤 같은 app-data profile로 restart 프로세스를 실행한다.
- [ ] restart가 attachment association과 current projection을 다시 읽는다.
- [ ] stale/missing marker 또는 error count가 있으면 gate를 실패시킨다.

## 5. Architecture Notes
- [ ] smoke harness는 presentation/native/usecase 경계를 우회해 durable success를 만들지 않는다.
- [ ] fixture path는 native test boundary에만 있고 frontend에는 opaque descriptor만 전달된다.
- [ ] 제품 code에 smoke 전용 domain rule을 추가하지 않는다.

## 6. Configuration Rules
- [ ] isolated profile root를 시작 인자로 한 번 전달한다.
- [ ] 프로세스 중간 환경 변수 변경이나 외부 설정 파일을 사용하지 않는다.
- [ ] 기본 앱 실행 script 외 새 script를 만들지 않는다.

## 7. Logging Requirements
- [ ] smoke stdout은 marker/count/percentile만 허용하고 제목, 파일명과 path를 보고하지 않는다.
- [ ] Product Log에 fixture path/content를 추가하지 않는다.
- [ ] 실패 시 stable stage만 기록한다.

## 8. State Machine Requirements
- [ ] initial과 RestartVerification stage를 별도 terminal report로 검증한다.
- [ ] attachment operation의 active/failed/recovery state를 완료로 오인하지 않는다.
- [ ] restart report는 initial report의 in-memory state를 재사용하지 않는다.

## 9. TDD Plan
- [ ] packaged smoke validator의 missing/false attachment marker 거부 테스트를 실행한다.
- [ ] 현재 bundle과 binary로 initial journey를 실행한다.
- [ ] 같은 profile restart journey를 실행한다.
- [ ] 실패 stage가 나오면 해당 경계의 focused test를 먼저 추가하고 최소 수정한다.

## 10. Implementation Checklist
- [x] smoke contract와 direct binary invocation을 확인한다.
- [x] current asset bundle을 생성한다.
- [x] initial isolated profile smoke를 실행한다.
- [x] restart smoke를 실행한다.
- [x] marker, action/readback count, p95와 error count를 검증한다.

## 11. Validation Checklist
- [x] initial과 restart terminal marker가 passed다.
- [x] attachment import/readback marker가 true다.
- [x] error count가 0이다.
- [x] route/query p95가 300ms 이내다.
- [x] 같은 profile의 별도 프로세스가 durable attachment를 읽는다.
- [x] stdout과 UI report에 내부 ID/path/Git 용어가 없다.

## 12. Completion Report
- [x] validator 25건, smoke unit 21건과 current bundle 생성은 통과했다.
- [x] current binary direct initial smoke는 `PHASE012_PACKAGED_UI_DOCUMENT_ATTACHMENT_TAB_FAILED`로 실패했고 marker 강제 검사로 restart 진행을 차단했다.
- [x] 실패 screenshot에서 Assets media filter가 `기타`에 남아 text asset row와 linked-document action을 숨긴 상태를 확인했다.
- [x] 자동 smoke는 native opaque fixture 경계를 검증하며, 실제 OS dialog 성공은 사용자의 기존 확인 증거로 별도 취급한다.
- [x] Phase 6는 미완료이며 다음 태스크에서 filter 검증 후 `전체 파일` 복원 계약을 고친다.
- [x] task038 수정 후 fresh initial은 200 samples, p95 22ms, error 0, action 122, durable readback 46으로 통과했다.
- [x] 같은 profile의 별도 restart는 attachment와 Canvas durable readback을 모두 확인하고 통과했다.

## 13. Next Task Decision Hook
- [x] Phase 6 gate가 실패했음을 판단했다.
- [x] 통과하면 Phase 7 Backup 운영 경험의 첫 2~3개 기능 단위 태스크를 생성한다.
- [x] 가장 앞선 실패 stage인 asset filter restoration과 Document attachment route만 다음 범위로 정의했다.
- [x] `task038.md`를 생성한 뒤 즉시 실행한다.

## 14. Stop Conditions
- [ ] macOS GUI session이 없어 Tauri app을 시작할 수 없다.
- [ ] 다른 프로세스가 isolated profile을 점유한다.
- [ ] smoke가 사용자 실제 dialog 입력을 요구해 자동 진행할 수 없다.
- [ ] 데이터 손실 또는 사용자 결정이 필요한 제품 결함이 발견된다.
