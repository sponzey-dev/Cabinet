# Task 016. 실제 Current Store 기반 Home Summary 생산

## 1. Task Purpose
- [x] Home 총계를 실제 document/asset/Canvas current store에서 생산한다.
- [x] `HOME-004`의 repository 조합을 React가 아닌 infrastructure query adapter에서 수행한다.
- [x] 앱 재시작 후에도 Home이 저장된 실제 개수와 일치하게 한다.

## 2. Current Context
- [x] Task 014~015에서 summary 저장/DTO/transport/UI 표시 계약을 완성했다.
- [x] runtime은 zero summary인 `LocalWorkspaceHomeProjectionStore`만 직접 조회한다.
- [x] current document catalog, paged asset metadata catalog와 durable Canvas current catalog가 존재한다.

## 3. Scope
### Included
- [x] 기존 Home projection과 세 current catalog를 합성하는 local query adapter를 추가한다.
- [x] 문서·첨부·활성 Canvas 총계를 bounded scan으로 산출한다.
- [x] desktop Home runtime을 합성 adapter로 교체하고 재시작 readback을 검증한다.
### Excluded
- [x] archived Canvas는 활성 총계에서 제외한다.
- [x] attachment association 수가 아닌 unique asset metadata 수를 사용한다.
- [x] partial degradation UI는 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1
- [x] 문서 current identity 수와 unique asset metadata 수를 workspace별로 계산한다.
- [x] 100,000개 상한 또는 catalog 오류를 조용히 0으로 바꾸지 않는다.
### Functional Unit 2
- [x] workspace의 non-archived Canvas current record만 계산한다.
- [x] 다른 workspace 및 archived Canvas를 제외한다.
### Functional Unit 3
- [x] 기존 bounded Home 목록/backup/health를 보존하며 summary만 실제 값으로 교체한다.
- [x] desktop runtime 응답과 camelCase JSON에 실제 count가 포함된다.

## 5. Architecture Notes
- [x] 구현은 adapter 계층에 두고 `WorkspaceHomeProjectionPort`를 구현한다.
- [x] usecase와 React는 파일시스템 및 concrete catalog를 알지 않는다.
- [x] runtime composition root는 adapter 구현체만 조립한다.

## 6. Configuration Rules
- [x] 외부 설정을 추가하지 않고 100,000 상한과 asset page 500을 immutable local policy로 둔다.
- [x] runtime 중 환경 조회나 설정 변경을 하지 않는다.

## 7. Logging Requirements
- [x] 새 로그를 추가하지 않고 경로·파일명·workspace identity를 기록하지 않는다.

## 8. State Machine Requirements
- [x] 조회 합성이므로 새 상태머신은 추가하지 않는다.
- [x] catalog 실패는 기존 Home Failed 경로로 전달한다.

## 9. TDD Plan
- [x] 실제 세 store를 seed한 integration RED를 먼저 작성한다.
- [x] workspace 격리와 archived Canvas 제외를 검증한다.
- [x] 최소 adapter/runtime wiring 후 focused Rust 테스트를 실행한다.

## 10. Implementation Checklist
- [x] RED를 확인한다.
- [x] query adapter와 module export를 추가한다.
- [x] runtime composition을 교체한다.
- [x] focused Rust, Tauri Home runtime과 library check를 실행한다.

## 11. Validation Checklist
- [x] 문서 1, asset 2, 활성 Canvas 1 fixture가 그대로 응답된다.
- [x] 다른 workspace와 archived Canvas는 계산되지 않는다.
- [x] bounded Home recent 목록은 총계와 독립적으로 유지된다.
- [x] 저장소 오류를 0으로 위장하지 않는다.
- [x] filesystem 접근은 adapter에만 존재한다.

## 12. Completion Report
- [x] `LocalWorkspaceHomeQueryStore`와 runtime wiring을 추가했다. runtime 4/4, 관련 Rust 20/20, Tauri lib check와 diff check가 통과했다. summary source 하나의 실패가 Home 전체 실패가 되는 점은 후속 partial degradation 범위다.

## 13. Next Task Decision Hook
- [x] 현재 전체 실패로 처리되는 summary source 오류를 partial degradation으로 바꾸는 것을 우선 결함으로 선택한다.
- [x] Task 017을 하나만 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] 성능 상한 또는 partial degradation 정책에 사용자 결정이 필요하다.
