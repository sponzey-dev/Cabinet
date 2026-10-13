# Task 084. macOS 백그라운드 diff native runtime과 명령 경계

## 1. Task Purpose

- [x] Task 083의 authoritative operation을 macOS Tauri composition root에 조립한다.
- [x] `.tasks/plan.md` Phase 3, 5, 8의 start/status/cancel polling 경계를 실제 데스크톱 명령으로 제공한다.
- [x] 완료 후 대형 비교 요청은 계산을 기다리지 않고 `Accepted`를 반환하며 상태 조회로 terminal 결과를 얻을 수 있어야 한다.

## 2. Current Context

- [x] sync compare command는 `Complete|TooLarge`를 반환한다.
- [x] process-local registry, authoritative worker, cancellation CAS, expired status가 검증됐다.
- [x] 현재 Tauri main에는 background diff runtime과 명령 등록이 없다.
- [x] operation token은 내부 transport identity이며 사용자-facing surface에 표시하면 안 된다.

## 3. Scope

### Included

- [x] process-local registry, opaque ID source, background policy, pointer/version adapter를 조립한 runtime을 추가한다.
- [x] start/status/cancel native DTO와 안정적 error mapping을 추가한다.
- [x] Tauri state와 세 command를 등록하고 native integration test를 작성한다.

### Excluded

- [x] TypeScript transport/controller와 React UI는 후속 태스크로 넘긴다.
- [x] durable job journal 또는 앱 재시작 후 계산 재개를 구현하지 않는다.
- [x] worker 강제 종료와 thread pool을 추가하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] start는 target 검증, opaque token 생성, registry create 후 worker thread를 시작한다.
- [x] 응답은 `Accepted`이며 version/body/attachment 계산을 기다리지 않는다.
- [x] background `DiffPolicy`는 bootstrap에서 한 번 주입하고 runtime 중 변경하지 않는다.

### Functional Unit 2

- [x] status는 `Accepted|Running|Completed|Cancelled|Expired|Failed`와 completed diff를 반환한다.
- [x] completed attachment diff는 availability resolver를 거쳐 path와 asset ID 없이 label/status만 반환한다.
- [x] 새 runtime에서 이전 process token 조회는 `Expired`를 반환한다.

### Functional Unit 3

- [x] cancel은 Accepted/Running을 Cancelled로 전이하고 terminal too-late를 안정적 failure로 반환한다.
- [x] Tauri main이 세 command와 단일 shared runtime state를 등록한다.
- [x] command response의 raw operation token은 transport에만 존재하고 로그에 기록하지 않는다.

## 5. Architecture Notes

- [x] runtime은 composition/adapter 계층이며 도메인 결정을 기존 usecase에 위임한다.
- [x] 파일시스템은 local pointer/version/availability adapter만 접근한다.
- [x] thread는 clone된 process-local registry와 read-only adapter를 받고 전역 singleton을 사용하지 않는다.
- [x] response mapper는 내부 usecase 결과를 camelCase DTO로 변환한다.
- [x] sync command 계약을 변경하지 않는다.

## 6. Configuration Rules

- [x] registry capacity와 background diff policy는 생성자 입력 또는 bootstrap 상수로 한 번만 전달한다.
- [x] 환경 변수, 외부 설정 파일, 런타임 재설정을 추가하지 않는다.
- [x] 로컬 기본 실행에 외부 서버나 추가 설치를 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] accepted/running/terminal usecase event는 안정적 event name만 사용하고 본문/제목/raw token을 기록하지 않는다.
- [x] cancellation과 failure 외 사용자 click 로그를 추가하지 않는다.

### Field Debug Log

- [x] 기본 비활성 상태를 유지하고 새 진단 session을 추가하지 않는다.

### Development Log

- [x] thread 결과 확인을 production log로 출력하지 않고 테스트의 status polling으로 검증한다.

## 8. State Machine Requirements

- [x] 기존 `Accepted -> Running -> Completed|Cancelled|Failed`와 unknown `Expired`를 사용한다.
- [x] 늦은 worker completion은 registry expected-state CAS로 Cancelled를 덮어쓰지 않는다.
- [x] status polling은 terminal 상태를 boolean 조합이 아닌 state 문자열로 전달한다.

## 9. TDD Plan

- [x] native start가 300ms 내 Accepted를 반환하는 실패 테스트를 먼저 작성한다.
- [x] status polling이 Completed와 full diff/attachment DTO를 반환하는 테스트를 작성한다.
- [x] 새 runtime의 이전 token Expired, invalid token, cancellation error 경계를 테스트한다.
- [x] main command/state registration source contract를 RED로 확인한다.
- [x] 최소 runtime/DTO/command 조립 후 관련 Rust 테스트를 실행한다.

## 10. Implementation Checklist

- [x] native runtime test를 먼저 추가하고 RED를 확인한다.
- [x] runtime과 request/response DTO를 구현한다.
- [x] background thread와 registry clone을 조립한다.
- [x] attachment availability mapper와 error mapper를 재사용한다.
- [x] main state/command 등록을 추가한다.
- [x] desktop-shell tests 8개, Tauri binary cargo check, rustfmt check와 diff check를 실행한다.

## 11. Validation Checklist

- [x] start 응답 시간이 계산 크기와 분리되고 300ms 이하다.
- [x] completed status가 sync compare와 같은 body/title/attachment 의미를 가진다.
- [x] unknown token은 Expired이며 재시작 복구를 가장하지 않는다.
- [x] cancel과 worker final CAS가 경쟁해도 terminal state가 일관된다.
- [x] DTO에 파일 경로, snapshot ref, asset ID가 없다.
- [x] bootstrap 이후 환경 재조회와 전역 mutable state가 없다.
- [x] 관련 테스트와 build가 통과한다.

## 12. Completion Report

- [x] `DesktopDocumentDiffOperationRuntime`, start/status/cancel DTO, opaque process ID source, background policy와 세 Tauri command/state 등록을 추가했다.
- [x] RED에서 runtime/DTO 미정의를 확인했고 GREEN에서 native 테스트 8개가 통과했다. start는 300ms assertion을 통과했고 polling은 `completed`와 full diff를 반환했으며 restart token은 `expired`였다.
- [x] 다음 범위는 TypeScript command transport, explicit controller state, generation-safe polling/cancel/retry와 React 연결이다.

## 13. Next Task Decision Hook

- [x] plan 최종 목표는 TypeScript/UI 및 final release evidence가 남아 있어 아직 달성되지 않았다.
- [x] native 경계가 검증됐으므로 TypeScript transport와 controller state machine을 다음 태스크로 선택한다.
- [x] 다음 태스크를 transport mapping, polling state machine, stale response/cancel이라는 3개 기능으로 제한하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] runtime이 authoritative local store와 호환되지 않는다.
- [ ] start가 worker 계산을 동기적으로 기다린다.
- [ ] operation result를 DTO로 mapping할 때 첨부 identity가 노출된다.
- [ ] Tauri managed state가 thread-safe하지 않다.
