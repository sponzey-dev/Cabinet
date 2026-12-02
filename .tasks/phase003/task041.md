# Task 041. Native 백업 목록 command와 strict client query

## 1. Task Purpose
- [x] durable backup catalog를 Tauri 경계와 desktop client에 안전하게 연결한다.
- [x] Backup route가 재진입/재시작 시 bounded page를 읽을 application query를 제공한다.
- [x] path/checksum/content와 malformed native response를 fail-closed 처리한다.

## 2. Current Context
- [x] task039~040에서 bounded usecase와 durable adapter/restart를 완료했다.
- [x] 현재 `DesktopBackupClient`는 create/preview/restore만 있고 list method가 없다.
- [x] Backup snapshot에는 catalog/query/selection state가 없다.

## 3. Scope
### Included
- [x] native list request/response DTO와 runtime/Tauri command를 구현한다.
- [x] strict TS transport에 `listBackups` page parsing을 추가한다.
- [x] controller에 Loading/Ready/Empty/Failed query와 explicit selection을 추가한다.
### Excluded
- [x] catalog list UI는 후속 태스크로 넘긴다.
- [x] restore state machine과 package format은 변경하지 않는다.
- [x] filesystem을 frontend에서 직접 접근하지 않는다.

## 4. Functional Units
### Functional Unit 1. Native list boundary
- [ ] workspace/cursor/limit input을 usecase로 전달한다.
- [ ] record는 safe manifest summary, next cursor와 stable failure만 직렬화한다.
- [ ] command 등록 계약을 갱신한다.
### Functional Unit 2. Strict transport
- [ ] records 최대 50, unique package identity, newest-first와 next cursor를 검증한다.
- [ ] path/checksum/content/bytes가 중첩돼도 거부한다.
- [ ] parsed page와 records/manifest entries를 freeze한다.
### Functional Unit 3. Controller query/selection
- [ ] load는 Loading에서 Ready/Empty/Failed로 전이한다.
- [ ] 선택은 현재 loaded record identity만 허용하고 manifest를 current restore target으로 설정한다.
- [ ] stale generation 응답은 후속 entry integration에서 덮어쓰지 못하게 한다.

## 5. Architecture Notes
- [x] runtime은 usecase와 adapter를 composition하고 TS transport는 adapter 역할만 한다.
- [x] controller는 Tauri나 filesystem 타입을 import하지 않는다.
- [x] package identity는 command payload에만 사용하고 일반 UI label로 표시하지 않는다.

## 6. Configuration Rules
- [x] page limit은 명시적 request이며 최대 50이다.
- [x] 환경/config 재조회와 runtime mutation을 추가하지 않는다.

## 7. Logging Requirements
- [x] read query Product Log를 추가하지 않는다.
- [x] bridge error는 stable code만 전달하며 raw response를 기록하지 않는다.

## 8. State Machine Requirements
- [ ] query state와 restore operation state를 분리한다.
- [ ] stale response와 invalid selection을 명시적으로 거부한다.

## 9. TDD Plan
- [ ] native runtime/command contract 실패 테스트를 먼저 추가한다.
- [ ] transport malformed/sensitive response 실패 테스트를 먼저 추가한다.
- [ ] controller loading/empty/select/stale 테스트를 먼저 추가한다.
- [ ] 최소 구현 후 Rust/TS focused 회귀를 실행한다.

## 10. Implementation Checklist
- [ ] 실패 테스트 작성과 RED를 확인한다.
- [ ] native DTO/runtime/command를 구현한다.
- [ ] client interface/transport parser를 구현한다.
- [ ] controller query/selection을 구현한다.
- [ ] 포맷, bundle과 관련 테스트를 실행한다.

## 11. Validation Checklist
- [ ] 명시적 input/output과 inward dependency를 유지한다.
- [ ] 외부 I/O는 native adapter에만 있다.
- [ ] malformed page와 internal data 노출을 fail-closed 처리한다.
- [ ] fake client로 controller를 독립 테스트한다.
- [ ] restore operation과 catalog query 상태가 섞이지 않는다.

## 12. Completion Report
- [x] Native RED는 DTO/runtime method 부재로 실패했고 runtime list와 command 등록을 구현했다.
- [x] native restart catalog 1건과 command composition 1건이 통과했다.
- [x] controller/transport/surface TS 21건, 강화된 transport/controller 12건과 bundle build가 통과했다.
- [x] duplicate/unsorted/sensitive catalog response를 strict parser가 거부한다.
- [x] catalog UI 진입/선택/load-more 연결과 1,000 item 성능은 남아 있다.

## 13. Next Task Decision Hook
- [x] native/client query는 완료됐지만 사용자 흐름은 미달이다.
- [x] Backup catalog list/selection/load-more UI를 다음 태스크로 정의한다.
- [x] `task042.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] native DTO가 package path/checksum 노출을 요구한다.
- [ ] controller selection semantics가 restore preview guard와 충돌한다.
- [ ] clean architecture를 깨야 command를 연결할 수 있다.
