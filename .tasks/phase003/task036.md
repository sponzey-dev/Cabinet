# Task 036. 공유 첨부 연결 해제와 교차 메뉴 재시작 정합성

## 1. Task Purpose
- [x] 한 문서의 첨부 연결 해제가 다른 문서와 Canvas의 동일 asset 참조 및 원본을 보존하게 한다.
- [x] `.tasks/plan.md`의 `ASSET-015`~`ASSET-018`과 Phase 6 restart/cross-menu 완료 기준을 검증한다.
- [x] 연결 해제 완료를 command 응답이 아니라 Document, Assets와 Canvas durable readback으로 판단한다.

## 2. Current Context
- [x] task035에서 linked document current title convergence를 완료했다.
- [x] 기존 단위 테스트가 실제 native runtime 재시작 뒤 여러 메뉴의 동일 asset 상태를 한 흐름으로 검증하지 않음을 확인했다.
- [x] 현재 UI의 document scope unlink와 workspace detail 경계를 사용했다.
- [x] 실제 asset 원본 삭제/trash UI는 reference preflight가 없으므로 제외 상태를 유지한다.

## 3. Scope
### Included
- [x] 하나의 asset을 두 문서에 연결한 durable fixture를 구성했다.
- [x] 첫 문서에서 unlink 후 두 번째 문서 association, workspace detail과 asset 원본 bytes를 검증했다.
- [x] Canvas asset card가 재시작 뒤 available 상태와 safe metadata를 유지하는지 검증했다.
### Excluded
- [ ] asset 원본 삭제 또는 trash command를 추가하지 않는다.
- [ ] binary diff, 서버 저장소와 협업 기능을 추가하지 않는다.
- [ ] 새로운 durable schema를 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Shared association unlink
- [x] 입력은 workspace, source document, asset, operation identity와 expected current version이다.
- [x] 출력은 source association 제거와 새 document revision이며 다른 association은 유지한다.
- [x] 기존 회귀 테스트로 stale guard 또는 저장 실패 시 부분 제거를 성공으로 반환하지 않음을 함께 검증했다.

### Functional Unit 2. Asset object and detail preservation
- [x] unlink 뒤 workspace asset detail은 남은 document 한 건과 current title을 반환한다.
- [x] preview/open 경계가 사용할 원본 object bytes가 storage에 그대로 남는다.
- [x] source document 목록에서만 asset이 사라지고 target document 목록에는 남는다.

### Functional Unit 3. Canvas and restart convergence
- [x] 동일 asset을 가리키는 Canvas card는 runtime 재시작 뒤 available이다.
- [x] Canvas label은 safe asset metadata이고 path/object key를 노출하지 않는다.
- [x] Document, Assets와 Canvas readback이 동일 asset identity를 내부적으로 가리킨다.

## 5. Architecture Notes
- [x] association mutation은 usecase와 port를 통하고 filesystem 직접 접근은 native test fixture/setup assertion에만 뒀다.
- [x] 원본 보존 여부를 UI 추측이나 reference count 후처리로 결정하지 않는다.
- [x] Document current/history, asset metadata/association과 Canvas target resolution 경계를 유지한다.
- [x] domain/usecase에 Tauri 또는 filesystem 타입을 추가하지 않았다.

## 6. Configuration Rules
- [x] 기존 immutable body/page/preview limits를 사용한다.
- [x] 환경 변수와 외부 설정 파일을 추가하거나 런타임 중간에 변경하지 않는다.

## 7. Logging Requirements
- [x] Product Log에는 제목, 파일명, 경로와 content를 추가하지 않았다.
- [x] Field Debug와 Development Log를 새로 요구하지 않았다.
- [x] 실패 검증은 stable error와 durable state assertion으로 수행한다.

## 8. State Machine Requirements
- [x] unlink operation의 guard, mutation, projection, verification terminal 상태를 기존 명시적 operation 계약으로 검증했다.
- [x] 다른 참조 보존은 boolean UI flag가 아니라 durable association/target readback으로 판단했다.
- [x] 새 상태머신이나 병렬 mutation 경로를 추가하지 않았다.

## 9. TDD Plan
- [x] shared asset cross-menu restart acceptance를 먼저 작성하고 fixture가 legacy create 경로를 사용한 결손을 확인했다.
- [x] source/target document list, workspace detail, object bytes/preview capability와 Canvas target을 각각 assert했다.
- [x] 제품 구현 변경 없이 fixture를 실제 authoritative create runtime으로 고치고 기존 shared unlink 테스트를 함께 실행했다.
- [x] 관련 Rust suite와 asset bundle을 실행했다.

## 10. Implementation Checklist
- [x] 기존 unlink/association/Canvas runtime과 테스트를 조사했다.
- [x] 실패하는 native acceptance test를 작성했다.
- [x] 제품 경로가 아닌 legacy fixture 결손만 고쳤고 adapter/usecase 구현은 변경하지 않았다.
- [x] 재시작 readback과 사용자-facing 안전성을 검증했다.
- [x] 테스트와 build 결과를 기록했다.

## 11. Validation Checklist
- [x] source document association만 제거된다.
- [x] target document association과 current title이 유지된다.
- [x] asset 원본 bytes와 preview capability가 유지된다.
- [x] Canvas asset card가 available로 유지된다.
- [x] 재시작 뒤에도 모든 결과가 같다.
- [x] serialized evidence에 path, bytes와 object key가 없다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.

## 12. Completion Report
- [x] 변경: `document_attachment_mutation_runtime_tests.rs`에 authoritative create/link/unlink/assets/Canvas restart acceptance를 추가했다.
- [x] 검증: focused acceptance 1건, 전체 attachment mutation runtime 6건, asset lifecycle usecase 4건, durable association adapter 1건과 desktop asset build가 모두 통과했다.
- [x] 기존 구현이 공유 참조 보존 계약을 충족했으며 제품 코드는 추가하지 않았다. 남은 Phase 6 위험은 현재 source fingerprint의 실제 package picker/drop/restart 증거다.

## 13. Next Task Decision Hook
- [x] `ASSET-001`~`ASSET-018` 달성 상태를 재평가했다.
- [x] real picker/drop과 package-level 메뉴 왕복 증거의 current source 검증이 남았음을 확인했다.
- [x] `task037.md`를 다음 태스크로 생성해 즉시 실행한다.
- [ ] Phase 6 package gate 결과에 따라 Phase 7 Backup의 첫 태스크를 생성한다.

## 14. Stop Conditions
- [ ] unlink API에 expected current guard 또는 idempotent operation identity가 없어 계약 재설계가 필요하다.
- [ ] shared object 보존을 검증할 storage/preview port가 없다.
- [ ] 실제 데이터 손실 또는 schema compatibility 결함이 발견돼 사용자 결정이 필요하다.
