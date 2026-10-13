# Task 066. End-to-end attachment availability in document diff

## 1. Task Purpose
- [x] Task 064~065 availability usecase/adapter를 desktop diff runtime부터 React diff UI까지 연결한다.
- [x] `.tasks/plan.md` Phase 3의 missing object 표시와 batch 조회 완료 기준을 충족한다.
- [x] 완료 후 사용자는 변경된 첨부 label 옆에서 실제 파일 누락 여부를 내부 경로 없이 확인할 수 있어야 한다.

## 2. Current Context
- [x] core availability usecase는 changed asset을 한 번의 batch 호출로 해석한다.
- [x] local resolver는 regular object와 Missing을 안전하게 구분한다.
- [x] native DTO/client/UI는 attachment delta label만 전달하고 availability를 버린다.
- [x] Task 065 resolver/preview/usecase 관련 테스트 10개가 통과했다.

## 3. Scope
### Included
- [x] desktop diff runtime에 resolver/usecase를 생성자 조립하고 typed failure를 기존 diff error로 mapping한다.
- [x] native DTO와 client-core/Tauri transport가 각 changed attachment의 Available/Missing을 전달한다.
- [x] React diff UI가 Missing을 한국어 상태로 표시하고 internal path/ID 비노출을 검증한다.
### Excluded
- [x] missing object 자동 복구와 restore apply blocking은 후속 restore 태스크로 넘긴다.
- [x] unchanged attachment 전체의 availability는 diff UI에서 조회하지 않는다.
- [x] 파일 열기/preview action은 diff workspace에 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] runtime은 compare 성공 후 workspace와 attachment diff를 availability usecase에 전달한다.
- [x] Missing은 성공 response에 남고 storage/corruption은 stable diff failure가 된다.
- [x] LegacyUnknown/empty diff는 filesystem 조회 없이 기존 결과를 유지한다.
### Functional Unit 2
- [x] native/client label과 relabel item은 `Available | Missing` 상태를 필수 필드로 가진다.
- [x] transport는 누락/알 수 없는 availability를 bridge failure로 거부한다.
- [x] raw asset ID와 object path는 wire JSON에 포함하지 않는다.
### Functional Unit 3
- [x] Missing item은 `파일을 찾을 수 없음` 상태를 텍스트로 표시해 색상에만 의존하지 않는다.
- [x] Available item에는 불필요한 정상 badge를 반복 표시하지 않는다.
- [x] LegacyUnknown과 Missing은 서로 다른 사용자 문구를 유지한다.

## 5. Architecture Notes
- [x] composition은 desktop adapter가 concrete resolver를 port로 usecase에 주입한다.
- [x] React는 filesystem을 호출하지 않고 client-core view만 렌더링한다.
- [x] usecase/domain에 Tauri/React/PathBuf를 누출하지 않는다.
- [x] native mapper가 internal asset identity를 제거하는 최종 경계다.

## 6. Configuration Rules
- [x] app-data root는 runtime 생성 시 한 번 전달한다.
- [x] 환경/외부 설정을 추가하거나 중간 재조회하지 않는다.
- [x] availability 표시 정책은 immutable typed contract로 유지한다.

## 7. Logging Requirements
### Product Log
- [x] Missing 정상 진단을 매 diff마다 로깅하지 않는다.
- [x] storage/corruption 기존 failure mapping 외 label/path를 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] runtime/transport/render assertion으로 대체한다.

## 8. State Machine Requirements
- [x] diff Loading/Ready/TooLarge/Failed 상태를 유지한다.
- [x] per-item availability는 Available/Missing enum으로 표현하고 boolean flag를 추가하지 않는다.

## 9. TDD Plan
- [x] native mapper/runtime Missing과 no-ID serialization 실패 테스트를 먼저 작성한다.
- [x] transport required availability/invalid shape 실패 테스트를 먼저 작성한다.
- [x] React Missing render와 LegacyUnknown 구분 실패 테스트를 먼저 작성한다.
- [x] 최소 composition/DTO/renderer 구현 후 focused 및 geometry 회귀를 실행한다.

## 10. Implementation Checklist
- [x] native/TS/UI 테스트를 먼저 수정하고 RED를 확인한다.
- [x] runtime availability composition과 error mapping을 구현한다.
- [x] native/client/transport DTO를 확장한다.
- [x] catalog 기반 Missing UI와 CSS를 구현한다.
- [x] Rust/Node focused tests, asset build, geometry, diff check를 실행한다.

## 11. Validation Checklist
- [x] Missing이 diff 성공 결과와 UI에 보존된다.
- [x] Available은 정상 label로 표시된다.
- [x] malformed availability가 bridge failure가 된다.
- [x] LegacyUnknown과 Missing 문구가 다르다.
- [x] wire/DOM에 asset ID, path, snapshot ref가 없다.
- [x] environment/log/dependency direction을 위반하지 않는다.

## 12. Completion Report
- [x] 변경 파일과 error/availability mapping을 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 남은 restore blocking/history pagination 범위를 기록한다.

- desktop diff runtime은 authoritative compare 후 local batch resolver를 호출하고 resolved delta만 native mapper에 전달한다.
- Missing은 성공 payload의 per-item `missing/Missing` 상태로 보존하며 storage failure는 retryable storage error, corruption은 repair-required diff error로 mapping한다.
- native/client/transport는 availability를 필수 검증하고 unknown 값을 bridge failure로 거부하며 asset ID/path는 전송하지 않는다.
- React는 Missing에만 catalog 문구 `파일을 찾을 수 없음`을 텍스트로 표시하고 LegacyUnknown 안내와 구분한다.
- RED는 native field 컴파일 실패 3건, transport mapping 1건, React render 1건이었다.
- GREEN은 native runtime 5개, Node focused 17개 및 추가 최종 15개 테스트, asset build, diff check가 통과했다. geometry는 35 run, 134 action, gap 0이다.
- 남은 범위는 restore preview/apply의 missing block, history cursor/load-more, background large diff다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 Phase 3의 history cursor 또는 background diff 잔여 범위를 재평가한다.
- [x] 실제 결과에 따라 다음 태스크를 즉시 생성하고 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] Missing과 storage corruption을 안전하게 구분할 수 없다.
- [ ] wire 호환성을 유지할 수 없다.
- [ ] 테스트/브라우저 환경이 없다.
- [ ] AGENTS와 충돌한다.
