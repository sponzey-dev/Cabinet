# 개발 루프 컨텍스트
Plan-SHA256: b29568a4619dba100367ea8823b70451997144752b61dc5aadf8acd65e963bd1
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS 개인 로컬 기능을 현재 소스에서 성공·실패·재시작 증거로 완성하고 핵심 문서를 일치시킨다.
현재 단계: Phase 7 — 검색과 기존 local REST (REQ-11/21), task026
다음 우선순위: Verify direct desktop/REST current-search candidate parity where same-profile evidence is missing; run both existing release-mode local-10k search benchmarks and record complete p95 measurements.
인수 기준:
- task024 current-only search projection/recovery complete: usecase freshness/generation/recovery/reconcile/writer 16/16; restore/asset-worker recovery 6/6; durable asset queues 3/3; FTS5 23/23; Tauri search/projection/recovery 12/12 and native repair 3/3. Total 63 passed; one release-only latency case intentionally ignored.
- task025 REST boundary complete: cabinet-server 37/37; Tauri lifecycle/worker/current read/search 11/11; desktop settings/transport/copy Node 13/13; usecase bearer/rate/audit 10/10; adapter durable audit/rate 6/6. Total 77 passed; one release-only latency case intentionally ignored.
- REST exposes only its existing exact five read/query routes; no writes, legacy route, MCP route, or new operation.
- Loopback listener, request gate, bearer rotation/revocation, bounded inputs, rate limit, and content-free audit fail closed; credential reveal only follows explicit lifecycle action.
- Desktop local REST settings reveal/copy state is transient and clears on status/disable/hide/route-leave as contracted.
- Desktop document search and existing REST search resolve the same current document candidates from one synthetic current corpus for matching single-term queries.
- Release-mode selected FTS5 desktop v2 search: 10,000 current documents + 5,000 asset metadata; 20 warmups, 200 samples, p95 <=150ms.
- Release-mode REST actual loopback search/read: 10,000 current documents; 20 warmups, 200 samples per operation, p95 <=300ms.
- Measured current commit-to-search freshness p95 <=1s on explicitly bounded synthetic workload, or report numerical miss and its blocker without claiming pass.
- Focused Rust/desktop tests use synthetic values/fake credentials only; no user data, Keychain, package, clean-machine, or human GUI claim is implied.
적용 규칙:
- TDD, Layered/Clean Architecture, 외부→내부 의존 방향을 지킨다.
- 사용자 데이터와 Keychain은 사용하지 않고 격리 synthetic data만 검증한다.
- Product/Field Debug/Development log의 민감정보 금지를 지킨다.
- Existing REST behavior only; keep listener/HTTP in boundary adapters and query policy in common usecases/ports.
- Preserve the existing dirty worktree; do not stage or commit.
문서 계약:
- 변경한 ownership boundary의 가장 가까운 source index와 조건부 코드 contract 문서를 동기화한다.
- REQ 상태는 PROJECT, artifact receipt는 MVP_RELEASE가 소유한다; receipt 없이는 새 package claim을 추가하지 않는다.
- source 책임/경계 변경이 있을 때만 source.md와 조건부 contract docs를 동기화한다.
미확정:
- Check whether the same-profile UI/REST candidate parity contract already has integration evidence; add a focused failing test first if it does not. No API addition or release claim.
