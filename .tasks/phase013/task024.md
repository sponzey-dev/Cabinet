# 작업 024: 로컬 packaged Quick Capture → Inbox 흐름 검증
Status: Completed

## 목표와 범위
- [x] 최신 isolated packaged app smoke에서 secondary Quick Capture window에 synthetic note를 입력·저장하고 main window의 Document handoff와 Inbox pending→completed readback을 검증한다.
- [x] 같은 profile restart에서 captured document가 남고 처리한 Inbox 항목이 재노출되지 않는지 확인한다.
- 제외: 사용자 데이터·실제 전역 단축키 권한·실사용 IME 승인, 다른 컴퓨터/clean-machine, MCP, production Keychain, capture feature 동작 변경.

## 방법 선택
- 현재 순간: task023 current receipt의 initial/restart/REST와 topology는 통과했지만 packaged UI workflow는 Quick Capture/Inbox를 실행하지 않는다. 기존 Runtime/unit tests는 있으나 local packaged window-flow evidence가 없다.
- 대상 언어·실행 단위: TypeScript desktop UI smoke + Rust/Tauri packaged test command and report contract; fresh local macOS arm64 `.app`.
- 지배적 위험: smoke-only secondary-window 자동화가 정상 사용 경로/production credential·profile을 건드리거나 여러 WebView에서 테스트를 중복 실행하는 것.
- 선택한 방법론·패턴: TDD로 packaged initial/restart report contract에 실패 케이스를 먼저 추가하고, smoke-mode에서만 허용되는 secondary window trigger와 bounded synthetic UI workflow를 구현한다.
- 검증 근거·종료 기준: RED report/wiring test, focused TS+Rust tests, fresh receipt의 initial/restart/REST/content-readback + topology pass; package output에는 synthetic contents·document identity·opaque Inbox token을 출력하지 않는다.

## 검증
- [x] RED: initial/restart report validation과 package UI source contract가 Quick Capture/Inbox 결과 누락을 거부하는 회귀 검사를 추가했다.
- [x] GREEN: packaged `initial`은 실제 Quick Capture surface input+keyboard submit+main-window handoff+Inbox completion을, `restart`는 Inbox 최종 상태 및 Search를 통한 captured document durable readback을 검증한다.
- [x] REFACTOR: 불필요. workflow는 격리 profile과 smoke-only Tauri command에 한정된다.
- [x] DOCS: source indexes, `MVP_RELEASE.md`, `PROJECT.md`, `README.md`, `SCHEDULE.md`, plan/state/context 동기화.
- [x] REVIEW: normal Quick Capture/Inbox path, report privacy, Keychain boundary, receipt identity, clean-machine scope를 확인했다.

## 결과
- 변경: smoke 전용 2차 Quick Capture 창 실행 및 main-window handoff/Inbox workflow, restart 뒤 저장 문서와 Inbox 상태 확인. 제품 Quick Capture 동작·production credential composition은 변경하지 않았다.
- 테스트: desktop TypeScript 1,030/1,030; 전체 `apps/desktop/src-tauri` Cargo suite 실행 대상 통과(정상 suite에서 release-only local-10k P1 1개는 의도적 ignore); focused packaged smoke TS 45/45 및 Tauri contract 38/38. 2026-09-30 fresh unsigned arm64 package build와 같은 receipt의 `initial,restart,rest`, topology 1k/5k/10k (3 profiles/0 findings) 통과.
- 문서: artifact identity와 현재 범위를 `MVP_RELEASE.md`, `PROJECT.md`, `README.md`, `SCHEDULE.md`, `.tasks/plan.md`, `.tasks/state.md`, `.tasks/context.md`에 동기화했다.
- 위험/다음: macOS 27.0 개발 호스트 로컬 자동 검증이다. Home recent shortcut에 Quick Capture 문서 포함은 확인되지 않아 durable restart 확인은 Search로 수행했다. 실제 사람 IME/global shortcut, production Keychain, 별도 macOS 26 clean-machine 설치는 이 작업 범위에서 검증하지 않았다. 다른 컴퓨터 검증은 사용자가 재요청할 때까지 유예한다. DOC-09 Git-engine sign-off 결정과 MCP 제외에 따른 workspace aggregate 미실행도 남아 있다.
