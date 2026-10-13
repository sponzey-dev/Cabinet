# Task 057. 전체 desktop release gate 회귀 정상화

## 1. Task Purpose
- [x] 전체 TypeScript gate에서 발견된 Canvas exposure 렌더 오류와 검색 benchmark count 불일치를 수정한다.
- [x] 현재 개인용 macOS 로컬 범위와 충돌하는 remote/self-host executable smoke를 release test 집합에서 제거한다.
- [x] 전체 desktop 테스트가 실제 제품 범위와 일치하게 통과하도록 한다.

## 2. Current Context
- [x] 전체 567개 테스트 중 563개 통과, 4개 실패를 재현했다.
- [x] Canvas Ready/Recovery fixture에서 catalog가 존재하지만 entries가 없는 경우 `.length` 접근이 예외를 발생시킨다.
- [x] 검색 UI는 50개 결과 중 첫 페이지 20개를 렌더하지만 benchmark는 50개 DOM row를 기대한다.
- [x] remote product smoke는 필수 인자 없이 test glob에서 실행되며 현재 금지된 self-host/remote 범위를 검증한다.

## 3. Scope
### Included
- [x] Canvas catalog optional entries guard를 추가한다.
- [x] query render benchmark의 search visible bounded count를 실제 20개 pagination 계약과 맞춘다.
- [x] deferred remote/self-host executable smoke 파일을 제거한다.
### Excluded
- [x] Canvas 기능과 검색 page size를 변경하지 않는다.
- [x] remote/self-host 제품 기능을 새로 구현하거나 활성화하지 않는다.
- [x] 테스트 실패를 skip 또는 무조건 성공 처리하지 않는다.

## 4. Functional Units
### Functional Unit 1. Canvas safe rendering
- [x] catalog entries가 없거나 catalog가 error/recovery shape일 때 picker를 렌더하지 않는다.
- [x] Ready와 Recovery exposure fixtures가 사용자 안전 markup을 생성한다.

### Functional Unit 2. Search benchmark contract
- [x] backend bounded result 50과 visible first window 20을 구분한다.
- [x] benchmark는 visible row 20개와 marker를 assertion하고 p95 300ms/error 0을 유지한다.

### Functional Unit 3. Deferred smoke cleanup
- [x] self-host server/token을 요구하는 remote product smoke를 현재 desktop test glob에서 제거한다.
- [x] macOS 개인용 로컬 release gate만 남긴다.

## 5. Architecture Notes
- [x] presentation guard와 benchmark fixture만 변경한다.
- [x] domain/usecase/adapter 계약과 runtime 설정을 변경하지 않는다.
- [x] deferred capability를 현재 release gate에 포함하지 않는 AGENTS 규칙을 적용한다.

## 6. Configuration Rules
- [x] 설정 및 환경 변수를 추가하지 않는다.
- [x] remote server/token 요구를 현재 gate에서 제거한다.

## 7. Logging Requirements
- [x] 제품 로그 변경은 없다.
- [x] benchmark 출력은 count, percentile과 stable failure code만 유지한다.

## 8. State Machine Requirements
- [x] 상태 전이 변경은 없으며 기존 snapshot shape를 안전하게 표시한다.

## 9. TDD Plan
- [x] 전체 gate에서 4개 RED를 먼저 확인했다.
- [x] 세 최소 변경 후 exposure, query benchmark와 전체 desktop tests를 순서대로 실행한다.
- [x] benchmark marker/count/error/p95를 모두 확인한다.

## 10. Implementation Checklist
- [x] Canvas catalog entries guard를 수정한다.
- [x] search benchmark visible count를 20으로 수정한다.
- [x] deferred remote smoke를 삭제한다.
- [x] focused tests, benchmark, 전체 tests와 desktop build를 실행한다.

## 11. Validation Checklist
- [x] Canvas exposure gate 2개가 통과한다.
- [x] query benchmark 8개 query가 모두 통과한다.
- [x] 전체 desktop TypeScript test가 실패 0개다.
- [x] current scope 밖 remote smoke가 release gate에 없다.

## 12. Completion Report
- [x] 전체 gate에서 Canvas TypeError 2개, search result count 실패 1개와 remote smoke 실행 실패 1개를 RED로 확인했다.
- [x] Canvas catalog optional entries guard, search visible page count 20과 deferred remote smoke 제거를 적용했다.
- [x] exposure focused 테스트 2개 통과와 query benchmark 8개 모두 marker/count/error/p95 통과를 확인했다.
- [x] 전체 `apps/desktop/tests/*.ts` 실행 결과 566개 통과, 실패 0개를 확인했다.
- [x] current release gate는 macOS 개인용 로컬 범위와 일치하며 remote server/token을 요구하지 않는다.
- [x] Task 056에서 남긴 actual accessibility collector가 다음 gap이다.

## 13. Next Task Decision Hook
- [x] Task 056의 accessibility collector를 Task 058로 재개한다.
- [x] plan 목표가 남으므로 Task 058을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] search first page size가 product contract와 테스트에서 서로 다르다.
- [ ] remote smoke가 현재 활성 release 범위라는 상위 문서 근거가 발견된다.
