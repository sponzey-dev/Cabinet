# Task 002. 동일 clean profile의 두 번째 프로세스로 첨부 restart readback을 검증한다

## 1. Task Purpose

- [x] Task 001에서 필수화한 restart evidence를 실제 두 번째 애플리케이션 프로세스에서 생성한다.
- [x] `plan.md` Phase 0과 `ATT-001`, `OPS-001`의 clean-profile restart 증거를 완성한다.
- [x] 완료 후 packaged smoke runner는 같은 profile로 initial journey와 restart verification을 순서대로 실행하고 두 증거를 결합한다.

## 2. Current Context

- [x] Task 001은 import/current/document/restart 증거를 분리하고 restart 누락 시 실패하게 했다.
- [x] 현재 UI smoke는 한 프로세스에서 initial journey를 끝내고 종료하므로 restart marker는 의도적으로 false다.
- [x] 외부 runner는 임시 profile을 만들지만 한 번만 프로세스를 실행한 뒤 삭제한다.
- [x] 같은 profile을 두 번째 프로세스에 전달하면 기존 workspace projection과 asset association을 재조회할 수 있다.
- [x] 프로세스 단계는 bootstrap에서 최초 한 번 받아 immutable smoke mode로 전달해야 한다.

## 3. Scope

### Included

- [x] initial과 restart-verification을 구분하는 immutable packaged smoke stage를 composition root에 추가한다.
- [x] runner가 같은 임시 profile로 두 프로세스를 순차 실행하고 initial evidence와 restart evidence를 결합한다.
- [x] restart UI journey가 최근 문서를 열고 첨부 tab의 durable item과 detail을 확인한 뒤 전용 report를 제출한다.

### Excluded

- [x] 실제 사용자 파일 dialog 자동화는 하지 않고 명시적 test picker adapter를 유지한다.
- [x] 첨부 상태머신과 UI 디자인은 변경하지 않는다.
- [x] graph restart evidence와 screenshot baseline은 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1. 명시적 smoke stage

- [x] 입력은 CLI/bootstrap이 최초 한 번 수신한 `initial` 또는 `restartVerification` stage다.
- [x] 출력은 UI가 읽는 immutable mode response다.
- [x] initial stage는 restart가 필요함을 보고하고 profile을 보존한 채 정상 종료한다.
- [x] 알 수 없는 stage 또는 profile 누락은 안정적인 오류로 실패한다.

### Functional Unit 2. 두 프로세스 runner

- [x] 입력은 packaged binary, 명시적 timeout, runner가 만든 profile root다.
- [x] 출력은 결합된 구조화 증거와 최종 성공/실패다.
- [x] initial 성공 뒤 같은 profile로 restart-verification을 실행하고 profile은 마지막에 한 번만 삭제한다.
- [x] initial 실패, restart 실패, timeout, marker 누락 시 다음 단계로 진행하지 않는다.

### Functional Unit 3. restart attachment readback journey

- [x] 입력은 restart mode와 재사용된 application data profile이다.
- [x] 출력은 attachment restart readback 전용 report다.
- [x] 최근 문서 재열기, 첨부 tab item 조회, detail 조회가 모두 성공해야 true다.
- [x] 새 import, fixture 생성, 누적 count, 이전 boolean 재보고로 대체할 수 없다.

## 5. Architecture Notes

- [x] 변경 계층은 bootstrap/composition root, packaged test adapter, UI smoke adapter다.
- [x] 제품 도메인, attachment usecase, repository contract는 변경하지 않는다.
- [x] stage는 bootstrap에서 생성자 인자로 전달하고 전역 환경을 재조회하지 않는다.
- [x] profile filesystem 수명은 외부 runner 경계가 소유한다.
- [x] restart report는 attachment identity, path, filename, document body를 포함하지 않는다.
- [x] UI는 platform command bridge를 smoke adapter를 통해서만 호출한다.

## 6. Configuration Rules

- [x] stage와 profile root는 프로세스 시작 시 한 번만 수신한다.
- [x] 실행 중 stage를 변경하는 command를 만들지 않는다.
- [x] mode object를 immutable 값으로 관리한다.
- [x] 테스트는 stage와 profile을 함수/생성자 인자로 전달한다.
- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] normal product mode의 기본값은 disabled를 유지한다.

## 7. Logging Requirements

### Product Log

- [x] packaged test stdout에는 stable stage marker와 error code만 출력한다.
- [x] initial/restart terminal 결과만 출력한다.
- [x] profile path, filename, document/asset identity, body를 출력하지 않는다.

### Field Debug Log

- [x] 추가하지 않는다.
- [x] packaged test stage를 Field Debug 활성화 수단으로 사용하지 않는다.
- [x] 마스킹이 필요한 데이터를 report에서 제외한다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] runner unit test에서 synthetic process 호출 순서만 검증한다.
- [x] 실제 profile path를 evidence artifact에 기록하지 않는다.
- [x] 프로덕션 기본 실행에 test stage 상세 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] runner 상태를 `Preparing -> InitialRunning -> InitialVerified -> RestartRunning -> RestartVerified -> Reporting -> Completed | Failed`로 정의한다.
- [x] initial 성공 전 restart 실행을 금지한다.
- [x] restart는 같은 profile identity guard를 만족해야 한다.
- [x] 각 프로세스 timeout과 non-zero exit를 `Failed`로 전이한다.
- [x] profile cleanup은 terminal 상태의 finally에서 한 번 실행한다.
- [x] UI stage는 bootstrap 후 변경되지 않는다.
- [x] 상태 전이를 순수 runner 테스트로 검증한다.

## 9. TDD Plan

- [x] runner가 한 번만 process를 실행하는 현재 구현을 실패시키는 two-spawn 테스트를 먼저 작성한다.
- [x] 두 번째 spawn이 같은 profile과 restart stage arg를 받는지 테스트한다.
- [x] initial 실패 시 restart를 시작하지 않는 테스트를 작성한다.
- [x] restart marker 누락/false와 detail readback 누락 테스트를 작성한다.
- [x] normal disabled mode와 invalid stage 경계 테스트를 작성한다.
- [x] process spawn은 injected test double로 대체한다.
- [x] stage/config가 명시적 인자로 전달되는지 테스트한다.
- [x] stdout error code가 비민감인지 검증한다.
- [x] runner 상태 전이를 테스트한다.
- [x] 최소 stage DTO, restart report, runner orchestration만 구현한다.
- [x] 중복 process 실행/분석 코드를 구조 정리하고 전체 테스트를 재실행한다.

## 10. Implementation Checklist

- [x] 실패하는 runner, mode, restart journey 테스트를 먼저 작성한다.
- [x] 기존 구현의 실패를 확인한다.
- [x] bootstrap stage와 mode response를 구현한다.
- [x] restart 전용 UI journey와 native completion command를 구현한다.
- [x] runner의 same-profile two-process orchestration을 구현한다.
- [x] profile cleanup과 timeout을 검증한다.
- [x] 환경 재조회나 runtime 설정 변경이 없는지 확인한다.
- [x] 비민감 marker와 오류 코드만 출력되는지 확인한다.
- [x] Tidy First 정리를 기능 변경과 구분한다.
- [x] 관련 TypeScript, JavaScript, Rust 테스트를 실행한다.

## 11. Validation Checklist

- [x] initial과 restart가 같은 profile을 사용한다.
- [x] 두 번째 프로세스가 실제 durable attachment를 UI query로 확인한다.
- [x] restart evidence를 이전 프로세스의 boolean으로 대체할 수 없다.
- [x] 도메인 계층 변경이 없다.
- [x] stage/report 입력과 출력이 명시적이다.
- [x] 환경 값이 중간에 재조회·변경되지 않는다.
- [x] spawn과 profile filesystem 접근은 runner 경계에만 있다.
- [x] process spawn은 test double로 대체 가능하다.
- [x] 로그 3단계 정책을 위반하지 않는다.
- [x] runner 흐름은 명시적 상태 전이로 표현된다.
- [x] 구조 정리와 기능 변경이 기록상 분리된다.

## 12. Completion Report

- [x] initial/restart stage를 bootstrap에서 고정하고 같은 clean profile을 사용하는 두 프로세스 실행 상태머신을 구현했다.
- [x] `packaged_ui_smoke.ts`, `desktop_entry.ts`, `react_workspace_home.ts`, native mode/report/command, runner와 계약 테스트를 수정했다.
- [x] RED에서 single-process runner, restart marker 누락, 제목 없는 최근 문서 계약, 재시작 attachment list 실패를 확인했다. GREEN에서 runner 10개, UI smoke 9개, home/authoring 계약 77개, native smoke 23개와 attachment runtime 16개가 통과했다.
- [x] 당시 packaged UI smoke 실행이 같은 profile의 두 프로세스로 `phase012_packaged_ui_smoke=passed`, 200 samples, p95 14ms, error 0을 보고했다. 해당 runner는 현재 스크립트 정리 정책에 따라 삭제됐다.
- [x] 실제 OS file dialog는 packaged fixture adapter로 대체했으므로 사용자가 선택하는 real-dialog 수동 검증은 후속 attachment UX 검증에 남겼다. profile path, 문서/첨부 identity, 파일명과 본문은 evidence에 기록하지 않았다.
- [x] 다음 우선순위는 실제 문서 링크 저장 후 재시작한 graph projection의 local/global UI readback을 구조화 증거로 만드는 Phase 0 graph evidence다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 달성 여부를 확인한다.
- [x] 남은 Phase 0 항목을 정리한다.
- [x] 실제 결과를 기준으로 다음 우선순위를 선택한다.
- [x] 다음 태스크를 2~3개 기능 단위로 제한한다.
- [x] 테스트와 검증을 포함한다.
- [x] `AGENTS.md` 충돌 여부를 확인한다.
- [x] 다음 연속 번호를 결정한다.
- [x] 필요한 경우 `task003.md`를 생성한다.
- [x] 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] 같은 profile 재사용이 플랫폼 보안 정책상 불가능하면 보고한다.
- [ ] 재시작 UI에서 durable 문서를 찾을 안전한 사용자-facing 경로가 없으면 보고한다.
- [ ] 프로세스 자동화 권한이 없어 검증할 수 없으면 보고한다.
- [ ] `AGENTS.md`와 충돌하는 runtime 설정 변경이 필요하면 중지한다.
- [ ] 테스트 환경에서 packaged process를 생성할 수 없으면 대체 계약 검증 후 제한점을 보고한다.
- [ ] 사용자 결정이 필요한 attachment semantics가 발견되면 중지한다.
