# Task 018. 첫 줄 제목과 Home Current 수렴 Acceptance

## 1. Task Purpose
- [x] 문서 첫 줄 제목 변경이 실제 Home command와 재시작 readback까지 수렴함을 검증한다.
- [x] Phase 2의 title/current convergence 종료 증거를 만든다.
- [x] 별도 제목 metadata나 UI 배열 재계산 없이 durable projection을 사용한다.

## 2. Current Context
- [x] mutation runtime은 첫 줄에서 제목을 파생하고 Home projection을 갱신한다.
- [x] Home runtime은 실제 current summary와 bounded recent projection을 합성한다.
- [x] 두 경로를 한 journey로 검증하는 테스트가 없다.

## 3. Scope
### Included
- [x] create/update 후 Home command title/count readback을 검증한다.
- [x] runtime 재생성 후 같은 title/count를 검증한다.
### Excluded
- [x] Graph/Canvas/Assets 제목 수렴은 Phase 3~6 교차 acceptance로 넘긴다.
- [x] UI screenshot은 제외한다.

## 4. Functional Units
### Functional Unit 1
- [x] 첫 줄 변경 save 뒤 recent title은 새 첫 줄과 같아야 한다.
- [x] documentCount는 current store의 1을 반환해야 한다.
### Functional Unit 2
- [x] Home runtime 재생성 뒤에도 title/count가 동일해야 한다.
- [x] filename/internal identity는 사용자 title로 사용하지 않는다.

## 5. Architecture Notes
- [x] acceptance는 desktop boundary를 통과하고 production runtime을 사용한다.
- [x] domain/usecase 구현은 변경하지 않는다.

## 6. Configuration Rules
- [x] 설정 변경이 없다.

## 7. Logging Requirements
- [x] 로그 변경이 없다.

## 8. State Machine Requirements
- [x] 기존 save/Home load state를 사용한다.

## 9. TDD Plan
- [x] durable journey acceptance를 추가한다.
- [x] 집중 테스트, 해당 Rust 테스트 바이너리 전체와 desktop library compile을 실행한다.

## 10. Implementation Checklist
- [x] production runtime만 사용해 acceptance를 작성한다.
- [x] restart readback을 검증한다.
- [x] Phase 2 종료 여부를 판단한다.

## 11. Validation Checklist
- [x] create/update/Home/restart가 통과한다.
- [x] Home title은 새 첫 줄이다.
- [x] Home document total은 실제 current count다.

## 12. Completion Report
- [x] `authoritative_mutation_updates_home_and_enqueues_projection_work_for_each_revision`을 실제 Home command와 재생성 readback까지 확장했다.
- [x] `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test document_mutation_runtime_tests authoritative_mutation_updates_home_and_enqueues_projection_work_for_each_revision`: 1 passed.
- [x] `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test document_mutation_runtime_tests`: 7 passed.
- [x] `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --lib`와 변경 파일 `git diff --check`가 통과했다.
- [x] 전체 `cargo fmt --check`는 기존 `src/main.rs` 포맷 차이를 발견했으며, 범위를 섞지 않고 변경한 테스트 파일만 `rustfmt`로 검증했다.
- [x] 실제 current 요약, 부분 장애 격리, 삭제 수렴, 제목 변경과 재시작 수렴 증거가 갖춰져 Phase 2를 완료로 판단한다.

## 13. Next Task Decision Hook
- [x] Phase 3 문서 workflow의 가장 높은 미충족 acceptance를 코드와 계획에서 다시 선정한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
