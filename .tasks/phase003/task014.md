# Task 014. Home Workspace Summary 계약과 저장 경계

## 1. Task Purpose
- [x] 제한된 Home 목록과 workspace 전체 문서·첨부·Canvas 총계를 분리하는 명시적 projection 계약을 정의한다.
- [x] `.tasks/plan.md`의 `HOME-004`와 Phase 2 workspace summary DTO 기반을 마련한다.
- [x] 이 태스크 완료 후 총계가 저장 round-trip과 조회 limit을 지나 command DTO까지 손실 없이 전달되어야 한다.

## 2. Current Context
- [x] Home projection은 recent/favorite/tag/change/unfinished의 bounded 목록과 backup/health만 저장한다.
- [x] UI는 bounded 배열 길이를 즐겨찾기·태그·최근 변경 수로 표시하며 전체 문서·첨부·Canvas 수를 제공하지 않는다.
- [x] 이전 Task 013에서 Phase 1 검색 결과 snippet 계약을 완료했다.
- [x] 실제 store별 총계 산출과 UI 표시는 후속 태스크에서 연결한다.

## 3. Scope
### Included
- [x] 문서·첨부·Canvas 총계 값 객체를 Home port에 추가한다.
- [x] local projection 저장/복원과 limit 적용에서 총계를 보존한다.
- [x] usecase output과 platform command DTO가 총계를 전달한다.
### Excluded
- [x] 실제 document/asset/Canvas store 집계는 후속 태스크로 넘긴다.
- [x] React Home 표시는 후속 태스크로 넘긴다.
- [x] server/SaaS 집계는 현재 제품 범위에서 제외한다.

## 4. Functional Units
### Functional Unit 1
- [x] `WorkspaceHomeSummaryProjection(document_count, asset_count, canvas_count)`를 정의한다.
- [x] 입력은 비음수 정수 총계이고 출력은 불변 summary다.
- [x] 기존 projection 생성자는 zero summary로 호환하고 명시적 builder로 summary를 설정한다.

### Functional Unit 2
- [x] local snapshot에 summary를 기록하고 재시작 readback에서 같은 값을 반환한다.
- [x] 목록 limit 적용과 recent 문서 mutation이 summary를 변경하거나 잘라내지 않는다.
- [x] summary line 누락은 zero summary로 호환하고 잘못된 숫자는 corrupted projection으로 거부한다.

### Functional Unit 3
- [x] Home usecase output과 desktop command result 및 Tauri DTO가 세 총계를 명시적 필드로 반환한다.
- [x] bounded 배열 길이와 전체 총계가 다른 fixture로 두 의미가 섞이지 않음을 검증한다.

## 5. Architecture Notes
- [x] 변경 계층은 port projection, local infrastructure adapter, Home usecase output, platform mapper다.
- [x] 의존 방향은 platform -> usecase -> port를 유지한다.
- [x] 파일시스템 접근은 local adapter에만 둔다.
- [x] UI나 framework 타입을 내부 계약에 추가하지 않는다.

## 6. Configuration Rules
- [x] 새 외부 설정과 환경 변수는 추가하지 않는다.
- [x] summary는 query 시 숨겨 조회하지 않고 projection 값으로 명시적으로 전달한다.

## 7. Logging Requirements
### Product Log
- [x] 새 로그를 추가하지 않는다. 총계 원문이나 경로를 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] 추가하지 않는다.

## 8. State Machine Requirements
- [x] 새 절차가 아닌 read-model 계약이므로 상태머신을 추가하지 않는다.
- [x] 기존 Home `Loading/Ready/Empty/Degraded/Failed` 판정은 목록 상태와 health 계약을 유지한다.

## 9. TDD Plan
- [x] adapter summary round-trip/limit 보존 실패 테스트를 먼저 작성한다.
- [x] usecase와 command mapping 실패 테스트를 먼저 작성한다.
- [x] 최소 값 객체와 mapper 구현 후 관련 Rust 테스트를 통과시킨다.
- [x] focused Rust 20개와 desktop Tauri library check를 통과시킨다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] summary 값 객체와 projection 전달을 구현한다.
- [x] snapshot encode/decode와 mutation 보존을 구현한다.
- [x] usecase와 command DTO mapping을 구현한다.
- [x] 변경 파일 rustfmt check와 관련 테스트를 실행한다.

## 11. Validation Checklist
- [x] bounded recent 1건과 document total 10,000건이 서로 다른 값으로 유지된다.
- [x] asset/canvas total이 snapshot 재시작 후 보존된다.
- [x] limit과 document mutation이 total을 암묵적으로 재계산하지 않는다.
- [x] 외부 I/O는 adapter에만 존재한다.
- [x] 환경 값과 로그 정책에 변화가 없다.

## 12. Completion Report
- [x] port/usecase/platform/local snapshot/Tauri DTO와 테스트를 변경했다. focused Rust 20/20 및 Tauri lib check가 통과했다. `cargo test --workspace`는 다른 프로젝트의 동시 Rust 빌드로 장시간 자원 경합이 발생해 중단했으며 관련 범위 검증에는 실패가 없다. 실제 store별 총계 산출은 후속 태스크다.

## 13. Next Task Decision Hook
- [x] command에 도달한 summary를 client/UI에 전달해 사용자에게 표시하는 Task 015를 선택한다.
- [x] 다음 태스크는 transport validation, UI model, React 표시 3개 단위로 제한한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] store 집계 계약에 사용자 결정이 필요한 충돌이 발견되었다.
