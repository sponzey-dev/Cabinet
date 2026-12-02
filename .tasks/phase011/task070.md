# 작업 070: Desktop MCP Child Host Boundary
Status: Blocked

## 목표와 범위
- [x] desktop-owned immutable launch-spec/stop contract를 RED로 검토했으나, stdio child를 desktop이 선기동하면 MCP client가 stdin/stdout을 소유할 수 없어 protocol contract와 충돌함을 확인했다.
- [ ] 사용자 결정: MCP client-owned stdio launch를 유지할 delivery mechanism, 또는 app-local IPC broker로의 명시적 scope 확장이 필요하다.
- 제외: REST listener, shared/remote MCP, Keychain token transport, package signing/notarization, UI connection management.

## 방법 선택
- 현재 순간: standalone `cabinet-server --mcp-stdio --app-data-root <absolute-root>`는 작동하지만 stdio transport는 MCP client가 child의 stdin/stdout을 소유해야 한다. desktop이 child를 자동 시작하면 연결 대상이 없거나 protocol stream을 가로채므로 자동-launch 요구와 양립하지 않는다.
- 대상 언어·실행 단위: macOS desktop composition/adapter boundary and focused child-host test.
- 지배적 위험: desktop app-data root가 untrusted protocol input으로 재해석되거나, child stdout/stderr/path가 UI/product log에 그대로 노출되는 것.
- 선택한 방법론·패턴: TDD spike로 immutable launch specification과 injected process boundary를 검증한 뒤, stdio ownership conflict가 확인되어 구현을 보류한다.
- 검증 근거·종료 기준: 사용자가 client-owned stdio launch delivery 또는 app-local IPC broker 중 하나를 선택한 뒤, 선택된 transport의 exact argv/IPC ownership과 shutdown smoke를 만든다.

## 검증
- [x] RED: absent host contract test was added and failed because no `mcp_child_host` module existed.
- [x] REVIEW: a temporary host implementation confirmed fixed argv/failure mapping but was removed before completion because a desktop-owned stdio child cannot serve an external MCP client.
- [ ] DECISION: choose client-owned stdio delivery or authorize an app-local IPC broker.
- [ ] DOCS: update after the selected transport is implemented; no source index change is retained for the removed spike.

## 결과
- 변경: no production source retained; temporary host spike/test removed after transport-ownership review.
- 테스트: RED compile failure observed; temporary focused host tests passed before removal and are not completion evidence.
- 문서: plan/state record the decision conflict.
- 위험/다음: stdio launch ownership is a material architecture decision; package actual-client smoke cannot be specified until it is resolved.
