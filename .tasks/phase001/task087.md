# Task 087. 현재 소스 기준 macOS 최종 문서 기능 릴리스 증거

## 1. Task Purpose

- [x] Task 078~086의 문서 저장, 이력, diff, 복원, 첨부와 background diff 결과를 현재 source fingerprint 기준으로 검증한다.
- [x] `.tasks/plan.md` Phase 8과 U5의 packaged macOS, p95 300ms, responsive/accessibility release gate를 완료한다.
- [x] 완료 후 계획의 최종 목표 달성 여부를 추정이 아닌 생성된 증거와 gate 결과로 판정한다.

## 2. Current Context

- [x] authoritative revision/diff/restore/attachment 경계와 background diff UI까지 단위·통합 테스트가 통과했다.
- [x] 기존 phase013 gate의 package journey, responsive stress, query/render performance와 source fingerprint 도구를 현재 소스에 적용했다.
- [x] Task 086의 신규 background diff composition 이후 모든 release evidence를 다시 생성했다.
- [x] 사용자 기존 dirty 변경을 되돌리거나 범위 밖 변경을 정리하지 않았다.

## 3. Scope

### Included

- [x] package smoke의 문서 작성·저장·재열기·이력 비교·복원 취소/확정·첨부 열기 readback 계약을 검증했다.
- [x] `1440x900`, `1180x800`, `960x720`, `760x640`과 별도 200% 확대에서 action clipping/overflow를 검증했다.
- [x] current/history/search/link/graph/canvas/attachment 조회 성능, background diff accepted 계약과 최종 fingerprint gate를 검증했다.

### Excluded

- [x] 타 OS 인증, 서버, SaaS, 멀티 사용자와 실시간 협업은 릴리스 조건에 포함하지 않았다.
- [x] production 경로에 smoke 전용 도메인 분기를 추가하지 않았다.
- [x] 사용자 기존 dirty 변경을 정리하거나 커밋하지 않았다.

## 4. Functional Units

### Functional Unit 1

- [x] native 테스트가 background diff의 accepted, status completion, cancellation과 expiry를 검증한다.
- [x] packaged binary는 clean local profile에서 stable journey, timing, fingerprint와 durable readback을 반환한다.
- [x] spinner나 process exit가 아니라 terminal readback으로 package journey 성공을 판정한다.

### Functional Unit 2

- [x] 7개 route를 4개 기준 viewport에서 총 28회 검사했다.
- [x] 별도 200% 확대에서 7개 route의 primary action, toolbar와 inspector clipping을 검사했다.
- [x] action manifest, 접근 가능한 이름과 raw ID/path/token 비노출 검사를 현재 번들에 적용했다.

### Functional Unit 3

- [x] 표준 200개 sample query/render profile을 p95 300ms 기준으로 측정했다.
- [x] source/app fingerprint가 실제 테스트 산출물과 일치하는지 최종 validator로 확인했다.
- [x] 최초 정확 뷰포트 실행에서 발견된 Canvas toolbar clipping을 수정하고 contract 및 실제 geometry gate를 재실행했다.

## 5. Architecture Notes

- [x] release harness는 public command, adapter와 UI boundary만 사용한다.
- [x] benchmark용 domain shortcut, test-only production branch와 hidden global state를 추가하지 않았다.
- [x] package report에는 stable 상태명, count, timing과 fingerprint만 포함한다.
- [x] 파일시스템과 process 실행을 release harness 경계에 유지했다.

## 6. Configuration Rules

- [x] clean local profile이 외부 DB, Git CLI, Node.js runtime과 수동 환경 파일을 요구하지 않는지 package gate로 검증했다.
- [x] smoke config를 process 시작 시 한 번 전달하고 실행 중 변경하지 않았다.
- [x] polling과 performance policy를 불변 입력으로 유지했다.

## 7. Logging Requirements

### Product Log

- [x] terminal operation과 failure에 stable event/error만 사용하고 본문·제목·파일명·token·경로를 제외했다.

### Field Debug Log

- [x] 기본 비활성화 및 scope/expiry 계약을 release evidence에서 검증했다.

### Development Log

- [x] production bundle 기본 동작에서 Development Log를 제외했다.

## 8. State Machine Requirements

- [x] package smoke가 명시적 단계 전이와 invalid transition 실패를 사용한다.
- [x] background diff가 `Accepted/Running`에서 terminal 상태로만 이동하는지 테스트했다.
- [x] timeout과 stale fingerprint가 `Passed`로 처리되지 않도록 validator로 검사했다.

## 9. TDD Plan

- [x] release validator와 viewport contract 테스트를 먼저 실행했다.
- [x] 정확한 viewport 누락과 Canvas clipping을 실패 gate로 재현했다.
- [x] 최소 CSS와 harness metadata 수정 후 관련 contract를 통과시켰다.
- [x] package, responsive, performance와 최종 release validator를 재실행했다.

## 10. Implementation Checklist

- [x] background diff native, transport와 UI 테스트를 실행했다.
- [x] responsive/action geometry와 200% 확대 gate를 실행했다.
- [x] query/render 및 accepted latency 성능 gate를 실행했다.
- [x] packaged macOS 앱을 빌드하고 clean-profile journey를 실행했다.
- [x] sensitive data/internal identity와 Development Log 검사를 실행했다.
- [x] current fingerprint 최종 release gate를 실행했다.

## 11. Validation Checklist

- [x] package journey가 저장·재열기·이력·diff·복원·첨부 관련 durable readback을 완료했다.
- [x] background diff start의 300ms accepted 계약과 polling terminal 결과가 native 테스트를 통과했다.
- [x] 4개 기준 viewport와 별도 200% 확대에서 primary action이 숨거나 잘리지 않았다.
- [x] 모든 측정 대상 사용자-facing 조회 p95가 300ms 이내였다.
- [x] raw ID, path, token, Git 용어와 민감 원문이 사용자 UI와 release report에 노출되지 않았다.
- [x] source fingerprint와 packaged app fingerprint가 현재 산출물과 일치했다.

## 12. Completion Report

- [x] `sh scripts/run_phase013_final_release_gate.sh`: 통과. 데스크톱 Node 317/317, Rust workspace all-target check, geometry, responsive, performance와 packaged gate가 모두 통과했다.
- [x] `node --test scripts/phase013_final_release_gate_tests.mjs`: 3/3 통과 후 증적 metadata 수정 뒤 다시 통과했다.
- [x] `node scripts/run_phase013_final_release_gate.mjs`: 최종 source fingerprint `5592289bf066c832512d9199b0deb30f8a88a0f7c3072a601ac7178b6bdc349b`로 통과했다.
- [x] geometry: 4개 viewport x 7개 route = 28회, action 135개, gap/clipping/overflow 0건이다.
- [x] responsive: 200% 확대 x 7개 route, action 153개, gap/clipping/overflow 0건이다.
- [x] query/render: 200 sample 기준 최대 p95 79.4845ms로 300ms budget 이내다.
- [x] packaged journey: p95 15ms, action 107회, durable readback 37회, app fingerprint `b3a98e0569eaf9debc5d97af4f9d03b6f172dcca240d071f154cfae96f1aafcf`다.
- [x] 수정 파일: viewport/responsive/final release harness, Canvas toolbar responsive CSS와 contract test, 본 태스크 및 계획 완료 증적이다.
- [x] 남은 범위는 현재 목표의 결함이 아니라 명시적으로 유예된 타 OS, 서버, SaaS, 멀티 사용자와 실시간 협업이다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` Definition of Done과 15개 requirement family를 현재 증거에 대조했다.
- [x] 현재 macOS 개인용 로컬 지식 관리 범위의 최종 목표가 충족되어 추가 태스크를 생성하지 않는다.
- [x] 유예 범위는 사용자의 명시적 활성화 전까지 다음 태스크로 만들지 않는다.

## 14. Stop Conditions

- [ ] macOS package build/sign/runtime 권한이 없어 binary를 실행할 수 없다.
- [ ] in-app browser/Chrome 실행 환경이 없어 viewport 검증을 수행할 수 없다.
- [ ] 외부 비밀값 또는 사용자 결정 없이는 해결할 수 없는 gate가 발생한다.
- [ ] 테스트 환경 자체의 손상으로 현재 source 결과를 판정할 수 없다.
