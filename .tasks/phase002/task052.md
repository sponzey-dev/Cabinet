# Task 052. Global graph runtime fixture 격리

## 1. Task Purpose
- [x] 병렬 실행되는 global graph runtime 테스트가 같은 임시 저장소를 공유하지 않게 한다.
- [x] 실제 제품 결함과 테스트 fixture 충돌을 분리해 전체 회귀 결과를 신뢰할 수 있게 한다.
- [x] 전체 자동 release gate를 다시 실행한다.

## 2. Current Context
- [x] Task 051의 캔버스 relation budget과 성능 테스트는 통과했다.
- [x] global graph 테스트 3개 중 2개가 projection count, label, pointer conflict로 비결정적으로 실패했다.
- [x] 같은 test binary의 병렬 thread가 PID와 해상도가 제한된 clock nonce만 사용해 동일 경로를 만들 수 있음을 확인했다.

## 3. Scope
### Included
- [x] 임시 디렉터리 identity에 process-local atomic sequence를 포함한다.
- [x] global graph runtime test를 반복 실행해 격리를 검증한다.
- [x] 전체 자동 gate를 재실행한다.
### Excluded
- [x] global graph 제품 코드, query 계약, 저장 schema를 변경하지 않는다.
- [x] 테스트를 단일 thread로 강제해 충돌을 숨기지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 같은 PID와 clock tick에서도 각 test fixture 경로가 고유해야 한다.
- [x] 테스트 종료 시 각 fixture는 자신이 소유한 경로만 제거한다.
### Functional Unit 2
- [x] global graph의 bounded page, safe label, invalid limit 테스트가 병렬 기본 설정에서 모두 통과해야 한다.
- [x] 전체 workspace test executable이 package working directory와 serial binary isolation을 보존해 통과해야 한다.

## 5. Architecture Notes
- [x] 변경은 test infrastructure에만 한정한다.
- [x] 제품의 domain/usecase/adapter 의존 방향과 runtime configuration은 변경하지 않는다.

## 6. Configuration Rules
- [x] 환경 변수나 외부 설정을 사용하지 않는다.
- [x] process-local test sequence는 제품 전역 상태가 아니며 test module 내부에만 둔다.

## 7. Logging Requirements
- [x] 제품 로그를 변경하지 않는다.
- [x] 임시 경로를 release evidence에 기록하지 않는다.

## 8. State Machine Requirements
- [x] 상태머신 변경은 필요하지 않다.

## 9. TDD Plan
- [x] 기존 병렬 실행에서 projection count, safe label, pointer conflict 실패를 관찰했다.
- [x] 최소 fixture identity 수정만 작성했다.
- [x] focused 반복과 전체 gate로 비결정성 제거를 검증한다.

## 10. Implementation Checklist
- [x] atomic sequence를 기존 PID/clock nonce에 추가했다.
- [x] focused test를 반복 실행한다.
- [x] 전체 Rust, desktop, packaged, visual, security gate를 실행한다.

## 11. Validation Checklist
- [x] global graph runtime 3/3이 5회 연속 통과한다.
- [x] 테스트 사이 projection, pointer, document metadata가 섞이지 않는다.
- [x] 전체 자동 release evidence가 통과한다.

## 12. Completion Report
- [x] 수정 파일: `apps/desktop/src-tauri/tests/global_graph_runtime_tests.rs`.
- [x] 실패 증거: node count 1/2, missing safe title, pointer conflict가 병렬 fixture 충돌로 발생했다.
- [x] focused global graph runtime 3/3을 5회 반복해 모두 통과했다.
- [x] Cargo `--all-targets --no-run`이 생성한 332개 test executable을 package working directory에서 직렬 실행해 332/332, exit 0을 확인했다.
- [x] desktop TypeScript 회귀 400/400을 통과했다.
- [x] 새로 빌드한 macOS package smoke는 sample 200, p95 33ms, error 0, action 112, durable readback 40으로 통과했다.
- [x] Phase 015 visual baseline은 4 viewport, 2 crop, 50 topology transition으로 통과했다.
- [x] current release security scan 5/5와 `git diff --check`를 통과했다.

## 13. Next Task Decision Hook
- [x] 자동 gate가 모두 통과했으므로 새 기능 태스크를 만들지 않고 실제 macOS file dialog 수동 gate를 보고한다.
- [ ] 다른 독립 실패가 있으면 그 원인 하나만 다음 태스크로 만든다.

## 14. Stop Conditions
- [x] 실제 macOS file dialog를 사람이 확인해야 하는 release candidate gate에 도달했다.
