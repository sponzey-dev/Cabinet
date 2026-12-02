# Task 065. Local asset availability batch adapter

## 1. Task Purpose
- [x] Task 064의 batch resolver port를 local content-addressed object store에 구현한다.
- [x] `.tasks/plan.md` Phase 3의 missing object 판정과 경계 I/O 분리 목표에 기여한다.
- [x] 완료 후 composition root가 concrete filesystem을 usecase에 노출하지 않고 resolver를 주입할 수 있어야 한다.

## 2. Current Context
- [x] availability port/usecase는 strict result completeness와 single batch call을 검증한다.
- [x] import publisher와 preview reader는 app-data 아래 동일 content-addressed object layout을 사용한다.
- [x] diff runtime에는 아직 availability adapter가 조립되지 않았다.
- [x] Task 064 관련 Rust 테스트 14개가 통과했다.

## 3. Scope
### Included
- [x] app-data root와 workspace/asset identity로 object path를 결정하는 local batch resolver를 구현한다.
- [x] regular file은 Available, not-found는 Missing, 비정상 file type은 CorruptedData로 반환한다.
- [x] directory traversal 없이 여러 ID를 요청 순서대로 한 batch result로 반환하는 adapter test를 작성한다.
### Excluded
- [x] diff runtime/native DTO와 React wiring은 후속 태스크로 넘긴다.
- [x] object bytes/hash 검증과 자동 복구는 구현하지 않는다.
- [x] metadata label 조회와 파일 삭제는 다루지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 validated WorkspaceId와 AssetId slice, 출력은 동일 ID별 availability record다.
- [x] content-addressed layout 외 경로를 읽지 않는다.
- [x] empty batch는 빈 결과를 반환한다.
### Functional Unit 2
- [x] symlink/directory/기타 non-regular entry를 available로 처리하지 않는다.
- [x] NotFound 외 filesystem error를 StorageUnavailable로 mapping한다.
- [x] 원문 path와 ID를 로그에 기록하지 않는다.

## 5. Architecture Notes
- [x] 구현은 `cabinet-adapters`에 두고 `cabinet-ports` trait만 구현한다.
- [x] usecase/domain은 PathBuf, fs metadata와 OS error를 import하지 않는다.
- [x] path 결정은 adapter 내부 private function에 둔다.
- [x] 외부 I/O는 이 adapter 경계에서만 수행한다.

## 6. Configuration Rules
- [x] root는 composition root에서 생성자 인자로 한 번 전달한다.
- [x] 환경 변수와 외부 설정 파일을 adapter 내부에서 읽지 않는다.
- [x] 실행 중 root를 변경하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 정상/누락 조회 로그를 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] filesystem fixture assertion으로 대체하고 production log를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 단일 read query라 상태머신을 추가하지 않는다.
- [x] 결과는 Available/Missing, 실패는 StorageUnavailable/CorruptedData enum으로 유지한다.

## 9. TDD Plan
- [x] available/missing/empty batch 실패 테스트를 먼저 작성한다.
- [x] directory/non-regular과 broken root 오류 실패 테스트를 먼저 작성한다.
- [x] 최소 resolver 구현 후 adapter/usecase 회귀를 실행한다.

## 10. Implementation Checklist
- [x] adapter 테스트를 먼저 작성하고 RED를 확인한다.
- [x] local resolver와 path mapper를 구현한다.
- [x] adapter module export를 추가한다.
- [x] focused tests, fmt, diff check를 실행한다.

## 11. Validation Checklist
- [x] regular object와 missing object가 정확히 구분된다.
- [x] non-regular object가 available로 오인되지 않는다.
- [x] batch 결과가 요청 ID와 일대일 대응한다.
- [x] adapter 외 계층에 filesystem 타입이 누출되지 않는다.
- [x] 환경/전역 설정/로그가 추가되지 않는다.

## 12. Completion Report
- [x] 변경 파일과 object layout 계약을 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 후속 native/client/UI wiring을 기록한다.

- adapter는 app-data의 `assets/objects/{workspace-hex}/{asset-prefix}/{asset-id}.bin` layout만 조회하며 regular file만 Available로 판정한다.
- NotFound는 Missing, directory/symlink 등 non-regular entry는 CorruptedData, 그 밖의 filesystem 실패는 StorageUnavailable로 mapping한다.
- RED는 adapter module 부재로 컴파일 실패했다.
- GREEN은 resolver 4개, preview reader 2개, availability usecase 4개 테스트가 모두 통과했고 fmt/diff check도 통과했다.
- 후속 범위는 desktop diff runtime 조립, native/client availability DTO와 missing 표시 UI다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 resolver를 diff runtime과 user-facing availability에 연결하는 태스크를 생성한다.
- [x] 실제 결과를 기준으로 다음 태스크를 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] publisher와 preview reader의 object layout이 충돌한다.
- [ ] safe object existence 판정이 불가능하다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.
