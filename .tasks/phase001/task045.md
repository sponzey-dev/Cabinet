# Task 045. Authoritative TypeScript document transport and save identity

## 1. Task Purpose

- [x] Desktop create/save/current/history/version 경로를 authoritative Tauri commands로 전환했다.
- [x] Client-generated path/version/snapshot metadata를 생성·저장 계약에서 제거했다.
- [x] 동일 save revision 재시도가 같은 operation ID를 재사용하게 했다.

## 2. Current Context

- [x] Task 044의 Rust mutation/query와 projection fanout 결과를 기준으로 시작했다.
- [x] 기존 TypeScript transport가 단일 legacy authoring command를 사용함을 확인했다.
- [x] Controller와 entry의 metadata generator 의존을 확인했다.
- [x] Restore는 legacy command로 유지하고 범위를 분리했다.

## 3. Scope

### Included

- [x] Create/save를 operation ID 기반 client 계약으로 변경했다.
- [x] Current/history/version을 authoritative query command에 연결했다.
- [x] Revision별 operation ID 생성과 retry 보존을 구현했다.

### Excluded

- [x] Rename/restore command 전환은 후속 태스크로 남겼다.
- [x] Restore용 legacy metadata generator는 유지했다.
- [x] History diff/attachment UI는 변경하지 않았다.

## 4. Functional Units

### Functional Unit 1

- [x] Create payload는 operation/workspace/document/body/author/summary만 전달한다.
- [x] Save payload는 operation/workspace/document/expected current/body/author/summary만 전달한다.
- [x] Mutation 성공 뒤 projection worker를 실행하고 failure flags를 보존한다.

### Functional Unit 2

- [x] Current의 version token/title/body를 path 없는 UI view로 변환한다.
- [x] History cursor/limit/revision metadata와 epoch timestamp를 client page로 변환한다.
- [x] Version token/body를 historical view로 변환한다.

### Functional Unit 3

- [x] Controller는 save revision 시작 시 operation ID를 한 번 생성한다.
- [x] `SaveFailed -> RetryRequested`는 같은 ID를 재사용한다.
- [x] 저장 중 대기한 다음 revision은 새 operation ID를 받는다.

## 5. Architecture Notes

- [x] Transport는 mutation/query/legacy authoring DTO mapping으로만 구성했다.
- [x] Client command에서 storage path, generated version ID, snapshot reference를 제거했다.
- [x] Operation ID source를 composition root에서 생성자 주입했다.
- [x] Current UI model은 native storage path를 요구하지 않는다.
- [x] Restore legacy 경로를 별도 command branch로 격리했다.
- [x] Native I/O는 Tauri transport 경계에만 있다.

## 6. Configuration Rules

- [x] Operation ID source를 bootstrap에서 한 번 조립했다.
- [x] Environment/외부 설정 파일/런타임 설정 변경을 추가하지 않았다.
- [x] 테스트에는 deterministic operation ID source를 주입했다.
- [x] macOS local desktop 범위와 외부 서비스 없는 실행을 유지했다.

## 7. Logging Requirements

### Product Log

- [x] TypeScript console/product log를 추가하지 않았다.
- [x] Stable error code와 retry/repair flags만 client error로 전달한다.
- [x] Body/title/path/operation ID를 로그에 남기지 않는다.

### Field Debug Log

- [x] Field Debug Log와 transport payload dump를 추가하지 않았다.
- [x] 기본 비활성 정책을 유지했다.

### Development Log

- [x] Recording transport assertion으로 command/DTO를 검증했다.
- [x] Production console output 없이 test fixture만 사용했다.

## 8. State Machine Requirements

- [x] 기존 save coordinator 상태머신을 유지했다.
- [x] Operation ID lifetime을 revision save attempt에 결합했다.
- [x] Retry는 같은 ID, queued revision은 새 ID를 사용한다.
- [x] RecoveryRequired와 stale completion의 기존 상태 전이를 유지했다.

## 9. TDD Plan

- [x] Authoritative command/payload RED 5건을 먼저 확인했다.
- [x] Controller operation source 변경 전 RED 6건을 확인했다.
- [x] Query version token/cursor mapping과 retry ID를 검증했다.
- [x] Client-core, transport, controller, entry 계약 테스트를 실행했다.
- [x] Rust mutation/query command tests와 desktop binary check를 실행했다.
- [x] Rustfmt/diff check와 desktop asset build를 실행했다.

## 10. Implementation Checklist

- [x] Tests와 client command interface를 먼저 변경했다.
- [x] Transport를 mutation/query/legacy command로 분기했다.
- [x] Native response guards와 history timestamp mapping을 추가했다.
- [x] Controller metadata generator를 operation ID source로 교체했다.
- [x] Entry create payload에서 path/version/snapshot을 제거했다.
- [x] Restore metadata generator를 명시적으로 유지했다.
- [x] Targeted tests, 회귀 tests, build를 통과시켰다.

## 11. Validation Checklist

- [x] Create/save가 `execute_desktop_document_mutation`을 호출한다.
- [x] Current/history/version이 `execute_desktop_document_query`를 호출한다.
- [x] Rename/preview/restore는 legacy command를 유지한다.
- [x] Create/save payload에 path/versionId/snapshotRef가 없다.
- [x] Retry operation ID는 동일하고 다음 revision ID는 다르다.
- [x] Mutation 성공 뒤 projection worker가 실행된다.
- [x] Error response에 body/path가 노출되지 않는다.
- [x] Node tests, Rust tests, binary check, asset build가 통과했다.

## 12. Completion Report

- [x] 수정: client-core command/view, Tauri transport, save controller, desktop entry 및 관련 tests를 갱신했다.
- [x] RED: transport 5 failures와 controller 6 failures를 구현 전에 확인했다.
- [x] GREEN: 관련 TypeScript 29 tests가 통과했다.
- [x] Rust: mutation 7 tests와 query 4 tests가 통과했다.
- [x] Build: desktop binary check, rustfmt/diff check, `build_desktop_assets.mjs`가 통과했다.
- [x] Evidence: create/save native payload에서 storage metadata가 제거됐고 cursor가 query request에 전달된다.
- [x] Evidence: retry 두 번은 `save-operation-1`, queued revision은 `save-operation-2`를 사용했다.
- [x] 잔여: restore/diff는 아직 legacy authoring command와 generated restore metadata를 사용한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표에 아직 도달하지 않았다.
- [x] 다음 우선순위를 read-only authoritative diff query 연결로 결정했다.
- [x] Restore mutation 전 diff preview 계약과 UI 연결을 먼저 고정한다.
- [x] 기능 범위를 diff request, result mapping, history UI action의 3개 이하로 제한한다.
- [x] `AGENTS.md` 경계/TDD 기준과 충돌이 없음을 확인했다.
- [x] Task 046을 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Authoritative command 계약이 UI 요구를 표현할 수 없다.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
