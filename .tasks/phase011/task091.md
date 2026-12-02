# 작업 091: Desktop-Owned Current-Knowledge Port Bundle
Status: Completed

## 목표와 범위

- [x] desktop process가 search/read/asset/related/recent의 같은 current storage authority를 제공하는 shared port bundle을 구성한다.
- [x] REST composition이 별도 file-backed reader가 아니라 이 bundle만 주입받을 수 있는 경계를 만든다.
- 제외: Tauri settings command/UI, listener status UI, MCP, remote/shared server.

## 방법 선택

- 현재 순간: desktop `DesktopV2KnowledgeSearchRuntime`/`DesktopV2KnowledgeAccessRuntime`는 private adapter와 search/read/related만 소유해 REST five-operation composition에 직접 주입할 수 없다.
- 대상 언어·실행 단위: desktop Rust composition boundary plus common current-knowledge port adapters.
- 지배적 위험: REST가 desktop write와 분리된 storage reader를 새로 열어 current snapshot 규칙을 깨는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; desktop-owned bundle factory, injected-port contract test, no legacy server composition.
- 검증 근거·종료 기준: one desktop bundle supplies all five common port interfaces and REST construction cannot take app-data path directly.

## 검증

- [x] RED: existing selected-resource desktop contract now requires one injected all-operation bundle.
- [x] GREEN: app startup opens one `Arc<PersonalLocalKnowledgePorts>`; v2 search/read/related runtimes and REST adapter bind that bundle without a path argument.
- [x] REFACTOR: preserved compatibility constructors, while the actual Tauri startup path uses only injected ports.
- [x] DOCS: desktop/server source indices record ownership and injection boundaries.
- [x] REVIEW: no separate REST reader, legacy server reuse, storage path/ID exposure or MCP.

## 결과

- 변경: desktop Tauri root owns a single current-knowledge port bundle; desktop v2 query boundaries and REST adapter consume it by interface.
- 테스트: `cargo test -p cabinet-desktop-shell --test v2_knowledge_search_runtime_tests --locked --offline --quiet` -> PASS (2, ignored 1); `cargo test -p cabinet-desktop-shell --test v2_knowledge_access_runtime_tests --locked --offline --quiet` -> PASS (1); `cargo test -p cabinet-server --test personal_local_rest_executor_tests --locked --offline` -> PASS (3); `cargo test -p cabinet-server --test personal_local_rest_http_runtime_tests --locked --offline --quiet` -> PASS (3); `cargo check -p cabinet-desktop-shell --locked --offline` -> PASS.
- 문서: `apps/desktop/src-tauri/src/source.md`, `crates/cabinet-server/src/source.md`.
- 위험/다음: Cargo package-cache lock was observed once during desktop check and resolved automatically; begin desktop lifecycle command/status composition without adding MCP or a separate reader.
