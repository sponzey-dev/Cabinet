# 작업 064: MCP Personal-Local Process Configuration
Status: Completed

## 목표와 범위
- [x] bundled MCP process가 explicit, validated desktop app-data-root/context configuration으로 personal-local port set과 knowledge session을 조립할 수 있게 한다.
- [x] configuration failure는 path/content/secret 없이 fixed stderr error code와 nonzero exit로 끝나며, legacy server bootstrap은 실행하지 않는다.
- 제외: desktop spawn UI, resources/read, audit/rate execution, REST listener, endpoint policy.

## 방법 선택
- 현재 순간: platform port set and generic runtime exist, but `cabinet-server --mcp-stdio` creates only a storage-free bootstrap session.
- 대상 언어·실행 단위: server binary composition boundary and platform personal-local port set.
- 지배적 위험: a user-supplied payload/environment value becoming authority, or app-data paths leaking to stdout/stderr.
- 선택한 방법론·패턴: one parsed process-mode configuration object, explicit root/identity arguments supplied by the desktop host, and immutable `TrustedAccessContext` built before stdio starts.
- 검증 근거·종료 기준: child-process test with a controlled app-data root completes initialize→search; malformed/missing configuration fails without path/config echo.

## 검증
- [x] RED: configured child process returned no `tools/call` result because it still used bootstrap-only session.
- [x] GREEN: configured process initializes and executes current search against the supplied root (3 process tests).
- [x] REFACTOR: exact process configuration is parsed once before legacy environment bootstrap; no-root bootstrap compatibility remains.
- [x] DOCS: server source index records startup-only root/context configuration.
- [x] REVIEW: invalid root exits 5 with fixed stderr code and neither stdout nor root echo.

## 결과
- 변경: validated process configuration and configured personal-local stdio session assembly.
- 테스트: process PASS (3); knowledge session PASS (2); composition non-disclosure PASS (1).
- 문서: `crates/cabinet-server/src/source.md` updated; desktop automatic host launch remains a package integration task.
- 위험/다음: document/asset resources/read and desktop host launch remain separate tasks.
