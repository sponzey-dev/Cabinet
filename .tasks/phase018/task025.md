# 작업 025: 기존 personal-local REST 경계
Status: Completed

## 목표와 범위
- [x] REST listener는 명시적 enable 때만 loopback에 bind되고 disable/quit/restart 뒤 비활성임을 확인한다.
- [x] 기존 다섯 read/query operation allowlist, 입력·크기 경계, bearer/rate/audit 순서, safe response를 검증한다.
- [x] credential reveal은 명시적 enable/rotate 응답에만 제한되고 UI 상태·clipboard 동작도 token을 불필요하게 보존하지 않는지 확인한다.
- [ ] 신규 API, remote/shared/server mode, MCP 및 사용자 계정/Keychain 실credential은 범위에서 제외한다.

## 방법 선택
- 현재 순간: task024에서 current-only FTS5 projection/recovery를 검증했다. 기존 REST는 opt-in loopback listener와 v2 current-knowledge allowlist로 한정되어 있다.
- 대상 언어·실행 단위: cabinet-server tests, Tauri REST lifecycle/worker/runtime integration, desktop local-REST transport/settings tests. Fake credentials와 synthetic data만 사용.
- 지배적 위험: loopback 경계 밖 listen, enable 전 credential 노출, rotation 뒤 구 credential 사용, malformed/unauthorized input 전 usecase I/O, audit 실패를 성공 응답으로 노출하는 것.
- 선택한 방법론·패턴: exact source/test indexes와 test contracts를 먼저 확인하고 existing suites를 실행한다. 새 동작/API는 더하지 않는다.
- 검증 근거·종료 기준: route allowlist, loopback/credential lifecycle, fail-closed gate·audit, bounded HTTP, settings transient-state suites 통과; no real credential/Keychain access.

## 검증
- [x] BASELINE: 관련 source indexes와 tests를 확인하고 dirty worktree 변경을 보존했다.
- [x] RED: 검토한 현재 계약 테스트에서 공백을 찾지 못해 새 실패 테스트는 필요하지 않았다.
- [x] GREEN: focused suites 통과; production code 변경 없음.
- [x] REFACTOR: 동작 변경이나 정리가 필요하지 않았다.
- [x] DOCS: existing source indexes가 현재 route/guard/lifecycle 경계와 일치한다; source 변경 없음.
- [x] REVIEW: fixture/credential scope를 지키고 release-only latency 테스트를 제외했다.

## 결과
- 변경: production code 변경 없음; 기존 REST 계약·인증·수명 주기 테스트가 모두 통과.
- 테스트: cabinet-server REST contract/gate/handler/HTTP/lifecycle suite 37/37; Tauri lifecycle/worker/current read/search 11/11 (v2 local-10k latency 1 ignored); settings/transport/copy Node 13/13; rate/audit/bearer usecase 10/10; durable audit/rate adapters 6/6. 총 77 passed, 0 failed, 1 ignored.
- 문서: task025 결과만 기록. 기존 source index가 정확해 동기화할 source 변경 없음.
- 위험/다음: 이 결과는 existing REST functional/security contract 증거다. local-10k release-mode latency와 desktop↔REST query parity는 task026에서 별도로 검증한다.
