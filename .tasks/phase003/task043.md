# Task 043. 복원 사전 검증 요약과 blocker UI

## 1. Task Purpose
- [x] 선택한 백업을 적용하기 전에 compatibility, 데이터 영향과 integrity blocker를 사용자가 확인하게 한다.
- [x] `BACKUP-005`~`BACKUP-007`의 preview/confirm 분리와 confirm 전 무변경 계약을 강화한다.

## 2. Current Context
- [x] preview usecase는 manifest integrity를 검증하고 AwaitingConfirmation/Failed를 반환한다.
- [x] 현재 UI dialog는 일반 경고만 표시해 어떤 데이터가 교체되는지 명확하지 않다.
- [x] manifest는 authoritative/rebuildable 8개 class, count/bytes와 schema version을 제공한다.

## 3. Scope
### Included
- [x] manifest에서 호환성, authoritative/rebuildable 영향 요약을 만드는 pure presenter를 추가한다.
- [x] confirmation dialog에 호환성, 교체 항목 수/크기와 재생성 대상 설명을 표시한다.
- [x] preview failure는 confirm을 숨기고 safe blocker/retry action만 제공한다.
### Excluded
- [x] package schema와 native restore mutation을 변경하지 않는다.
- [x] 파일명/path/checksum/content를 표시하지 않는다.
- [x] migration 실행 기능을 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Safe preflight projection
- [ ] schema 1은 호환, 그 외는 unsupported로 분류한다.
- [ ] authoritative 6개와 rebuildable 2개 class의 record/byte totals를 분리한다.
### Functional Unit 2. Confirmation presentation
- [ ] current workspace 교체 범위와 재생성 projection을 dialog에서 명시한다.
- [ ] confirm/cancel은 기존 focus restoration과 keyboard contract를 유지한다.
### Functional Unit 3. Blocked preview
- [ ] Failed/error state에서 confirm action을 렌더링하지 않는다.
- [ ] stable user-facing error와 preview retry만 제공한다.

## 5. Architecture Notes
- [x] pure presenter는 UI 외부 표현만 만들고 restore 규칙을 재구현하지 않는다.
- [x] native validation 결과가 최종 guard이며 UI는 성공을 만들지 않는다.

## 6. Configuration Rules
- [x] 설정/environment 변경이 없다.

## 7. Logging Requirements
- [x] UI preflight에 로그를 추가하지 않는다.

## 8. State Machine Requirements
- [ ] Ready -> Previewing -> AwaitingConfirmation/Failed 전이를 그대로 사용한다.
- [ ] Failed에서 Applying 전이를 만들지 않는다.

## 9. TDD Plan
- [ ] pure projection totals/compatibility 테스트를 먼저 작성한다.
- [ ] confirmation/blocker markup 테스트를 먼저 작성한다.
- [ ] 최소 presenter/UI 구현 뒤 관련 테스트와 bundle을 실행한다.

## 10. Implementation Checklist
- [ ] 실패 테스트 작성 후 최소 구현한다.
- [ ] internal data 비노출을 검증한다.
- [ ] 테스트와 bundle을 실행한다.

## 11. Validation Checklist
- [ ] preview 전 workspace mutation이 없다.
- [ ] blocked preview에 confirm이 없다.
- [ ] dialog가 영향 범위를 한국어로 명확히 표시한다.

## 12. Completion Report
- [x] schema compatibility와 authoritative/rebuildable count/bytes를 분리하는 pure presenter를 추가했다.
- [x] confirmation dialog가 교체 범위와 검색/관계 재구성을 설명하며 기존 focus/confirm/cancel 계약을 유지한다.
- [x] failed preview는 confirm 없이 safe retry action만 표시한다.
- [x] presenter/surface/controller/transport 28건과 bundle build가 통과했다.
- [x] 실제 package catalog 선택부터 restore/restart까지의 최신 bundle 증거는 다음 태스크에 남아 있다.

## 13. Next Task Decision Hook
- [x] 우선 최신 package에서 catalog 선택과 restore/reopen을 검증한 뒤 failure injection을 진행해야 한다.
- [x] `task044.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] manifest만으로 사용자 영향 요약을 안전하게 만들 수 없다.
