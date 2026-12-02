# 개발 루프 컨텍스트
Plan-SHA256: e691fa3c955908884dbf4a88f149d07c1f1ba96247730a9fdd02659a83341156
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS 개인 로컬 앱의 opt-in loopback REST v2 read/search를 package evidence까지 완성한다.
현재 단계: Achieved — Phase 5 release closeout complete.
다음 우선순위: 없음. 사용자가 새 범위를 승인할 때만 새 plan을 수립한다.
인수 기준:
- listener는 desktop-owned in-process adapter이며 별도 storage reader를 만들지 않는다.
- `127.0.0.1:0` bind 뒤 실제 endpoint만 제공하고 legacy/shared/write route를 노출하지 않는다.
- bearer/Keychain lifecycle은 `{Search, Read, Query}`만 허용하고 token·원문·path·internal ID를 노출하지 않는다.
- 다섯 REST route가 actual HTTP client와 current-only 계약을 통과한다.
- local-10k REST p95 300ms와 unsigned package smoke가 같은 fingerprint로 남는다.
적용 규칙:
- TDD/Tidy First, Clean Architecture: I/O는 adapter 뒤, usecase는 port만 사용한다.
- lifecycle은 pure transition과 effect를 분리하고 실패·recovery를 독립 테스트한다.
- config는 bootstrap에서 한 번 읽고 explicit immutable dependency로 전달한다.
- logs/audit에는 token·문서 원문·경로·internal ID를 남기지 않는다.
- macOS personal-local REST만 현재 gate이며 MCP·remote/shared·write·타 플랫폼은 deferred다.
문서 계약:
- `crates/cabinet-server/src/source.md`
- README, PROJECT, ROADMAP, MVP_RELEASE, SCHEDULE는 Phase 5에서 REST-only로 동기화한다.
미확정:
- settings UI transport and same-current-snapshot evidence
- desktop settings UI와 credential lifecycle evidence
- 없음
