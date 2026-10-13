# 작업 015: 기존 opt-in local REST 경계
Status: Completed

## 목표와 범위
- [x] Existing local REST remains explicit opt-in, loopback-only and disabled on restart; failed bind/rotation never publishes a false endpoint.
- [x] Trusted current read/search fails closed on invalid bearer/scope/rate limit/audit failure; desktop and REST search expose the same current candidates through safe DTOs.
- 포함: existing listener/token lifecycle, request worker, local access guard/rate/audit, v2 current read/search and desktop Settings/typed transport behavior.
- 제외: new endpoint, MCP, remote/server deployment, real credential/Keychain, 10k/p95 benchmark (Task 016), UI redesign and package/other-host acceptance.

## 방법 선택
- 현재 순간: Task 014 current Search freshness/recovery passed 74/74. Task 015 owns only the already-approved personal-local loopback API and its opt-in control flow.
- 대상 언어·실행 단위: Rust usecase/adapter/Tauri local runtime and TypeScript Settings controller/transport on isolated loopback fixtures with synthetic credentials.
- 지배적 위험: bearer leakage, unintended non-loopback listener, bypassed trusted scope, or REST/desktop candidate divergence.
- 선택한 방법론·패턴: inspect the indexed API/security owners first; reuse fakes/synthetic tokens only, and apply RED→GREEN if an access or parity defect reproduces.
- 검증 근거·종료 기준: enable/disable/rotate/restart lifecycle, bind rollback, unauthorized/limited/audit failure, no secret/path/content in DTO/log, and same current candidate parity; update PROJECT REQ-21 and source indexes.

## 검증
- [x] BASELINE: inspected lifecycle/access/search source indexes, the pre-existing modified worker-test diff, and test contracts; preserved that change.
- [x] GREEN: usecase 24/24, adapter 10/10, server REST boundary 37/37, Tauri lifecycle/request/v2 read-search 12/12, and desktop Settings/transport/copy/page/panel 16/16 (99/99 total). Release-only performance benchmarks were excluded for Task 016.
- [x] REFACTOR: not required; existing behavior met the contracts and no product code changed.
- [x] DOCS: source indexes and PROJECT REQ-21 describe the verified personal-local loopback contract without expanding the API.
- [x] REVIEW: synthetic credentials and documents only; actual loopback is `127.0.0.1`; restart defaults disabled; bind/rotation, bearer reveal, scope, rate-limit, audit, safe DTO and desktop/REST parity contracts passed. `git diff --check` pending.

## 결과
- 변경: tests and source/requirement documentation only; no product behavior change. The pre-existing modified `local_rest_request_worker_tests.rs` parity regression was inspected, preserved and included.
- 테스트: usecase 24/24 (`local_knowledge_access_guard`, rate/audit, credential/listener lifecycle, shared current read/search); adapter 10/10 (durable audit, rate limiter, current Search); server 37/37 (REST allowlist, request gate, guard, handler, executor, actual HTTP/socket/lifecycle, safe response); Tauri 12/12 (lifecycle, request worker, v2 read/search; release-only benchmark excluded); desktop TypeScript 16/16 (Settings/transport, route/panel and explicit-copy boundaries). Total 99/99.
- 문서: usecase, adapter, server, Tauri and desktop source indexes plus PROJECT REQ-11/21, README, ROADMAP, SCHEDULE, active plan/state/context synchronized; no package receipt.
- 위험/다음: Production Keychain account behavior and package/other-machine/human acceptance remain unverified and out of scope. Task 016 re-measures the current-source release p95/freshness gates; Phases 7–10 remain.
