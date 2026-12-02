# Task 042. 백업 목록 선택과 재진입 UI

## 1. Task Purpose
- [x] Backup 메뉴 진입 시 durable 최근 백업을 자동 조회하고 사용자가 선택하게 한다.
- [x] `BACKUP-004`~`BACKUP-006`의 목록/선택/preview 진입 UI를 완성한다.
- [x] 내부 package identity/path 없이 생성 시각·항목 수·크기만 표시한다.

## 2. Current Context
- [x] task041에서 native list command, strict transport와 controller query를 완료했다.
- [x] 현재 UI는 session manifest 하나만 표시하고 재시작 목록이 없다.

## 3. Scope
### Included
- [x] Backup route 진입 시 첫 20개를 자동 조회한다.
- [x] recent backup list, selected state, empty/error/retry와 load-more를 표시한다.
- [x] 선택한 manifest로 기존 restore preview action을 연결한다.
### Excluded
- [x] restore package format/state machine을 변경하지 않는다.
- [x] package ID/path를 visible label로 표시하지 않는다.
- [x] retention/delete 기능을 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Route query
- [ ] route 진입마다 현재 generation을 guard해 첫 page를 읽는다.
- [ ] stale response는 최신 snapshot을 덮어쓰지 않는다.
### Functional Unit 2. List and selection
- [ ] 생성 시각, 총 항목 수/크기와 선택 상태를 접근 가능한 button list로 표시한다.
- [ ] 선택 시 상세 manifest와 preview action이 같은 package를 가리킨다.
### Functional Unit 3. Empty/error/load-more
- [ ] empty는 백업 생성 action을 유지한다.
- [ ] failure는 stable user message와 retry를 제공한다.
- [ ] next cursor가 있을 때만 더 보기 action을 제공한다.

## 5. Architecture Notes
- [x] React는 controller callback만 호출하고 native/filesystem을 직접 접근하지 않는다.
- [x] query와 restore operation 상태를 별도 attribute/state로 유지한다.

## 6. Configuration Rules
- [x] page size 20을 명시적 상수로 전달하고 환경을 조회하지 않는다.

## 7. Logging Requirements
- [x] UI query 로그를 추가하지 않고 제목/path/identity를 표시하지 않는다.

## 8. State Machine Requirements
- [ ] catalog Idle/Loading/Ready/Empty/Failed를 UI 상태와 일치시킨다.
- [ ] restore Ready/Previewing/AwaitingConfirmation과 혼합하지 않는다.

## 9. TDD Plan
- [ ] list/empty/error/load-more/selection markup 실패 테스트를 먼저 작성한다.
- [ ] entry callback과 generation guard contract를 검증한다.
- [ ] 최소 UI/entry 연결 후 TS/bundle/package smoke를 실행한다.

## 10. Implementation Checklist
- [x] 실패 UI 테스트를 작성한다.
- [x] surface callback/list presentation을 구현한다.
- [x] entry load/select/load-more를 연결한다.
- [x] 생성 완료 뒤 catalog refresh를 연결한다.
- [x] 테스트와 bundle을 실행한다.

## 11. Validation Checklist
- [ ] 재진입/재시작 목록이 durable source를 사용한다.
- [ ] visible UI에 package identity/path/checksum이 없다.
- [ ] keyboard focus와 selected aria 상태가 명확하다.
- [ ] preview target과 선택 항목이 일치한다.

## 12. Completion Report
- [x] Backup surface에 safe recent list, selected aria state, empty/loading/error retry와 load-more를 추가했다.
- [x] route startup recovery 뒤 catalog를 순차 load해 generation 경쟁으로 상태가 유실되지 않게 했다.
- [x] 생성 완료 뒤 catalog를 다시 읽고 선택한 loaded manifest만 restore target으로 허용한다.
- [x] TS backup/package smoke 44건, native runtime/command 6건, rustfmt check와 bundle build가 통과했다.
- [x] UI는 package identity/cursor/path/checksum을 표시하지 않는다.

## 13. Next Task Decision Hook
- [x] Phase 7 restore preflight는 compatibility/impact/blocker presentation이 부족하다.
- [x] `task043.md`를 생성하고 다음 2~3개 기능 단위로 실행한다.

## 14. Stop Conditions
- [ ] 사용자-facing 백업 label에 추가 naming 정책 결정이 필요하다.
- [ ] 선택과 restore preview identity가 안정적으로 결합되지 않는다.
