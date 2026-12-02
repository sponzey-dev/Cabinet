# 작업 090: Personal-Local REST Lifecycle Composition
Status: Completed

## 목표와 범위

- [x] lifecycle `BindLoopback`/`StopListener` effect를 actual REST socket owner와 persistent request serving state에 연결한다.
- [x] enable 후 actual endpoint, disable 후 connection refusal을 focused composition test로 증명한다.
- 제외: desktop UI command binding, Keychain UI, multi-request throughput/performance, MCP.

## 방법 선택

- 현재 순간: task087–089은 actual bind와 one-request HTTP success를 증명했지만 lifecycle executor와 long-lived desktop-owned runtime은 연결되지 않았다.
- 대상 언어·실행 단위: Rust `cabinet-server` REST-only composition/runtime owner with injected current ports and credential/rate/audit adapters.
- 지배적 위험: legacy shared/write server composition 재사용, disable 후 socket 생존, actual endpoint의 사전 추정.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; lifecycle effect facade with explicit listener handle/state and actual connect lifecycle assertions.
- 검증 근거·종료 기준: enable creates actual endpoint only after bind, disable closes it, and no legacy registry/route is reachable.

## 검증

- [x] RED: lifecycle composition effect module 부재를 actual bind/stop test로 재현했다.
- [x] GREEN: injected credential lifecycle, REST-only socket owner와 enabled `serve_one` actual-client flow를 통과시켰다.
- [x] REFACTOR: generator/store/listener를 explicit `RefCell` ownership으로 유지하고 disabled serving을 fail-closed로 분리했다.
- [x] DOCS: source index와 lifecycle composition contract를 동기화했다.
- [x] REVIEW: no legacy server composition, wildcard bind, external configuration or MCP ownership.

## 결과

- 변경: injected bearer generator/store lifecycle, actual socket ownership and enabled composition `serve_one` boundary.
- 테스트: `cargo test -p cabinet-server --test personal_local_rest_lifecycle_composition_tests --locked --offline --quiet` -> PASS (3); `cargo check -p cabinet-server --locked --offline` -> PASS.
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: desktop process composition and UI command binding remain pending.
