# 작업 040: Desktop UI V2 Knowledge Search Compatibility Audit
Status: Completed

## 목표와 범위
- [x] current desktop search boundary가 v2 common search contract를 소비하도록 작은 compatibility adapter를 둘 수 있는지 source/test evidence로 결정한다.
- [x] UI rewrite 없이 가능한 최소 contract bridge와 불가능한 경우의 precise dependency를 분리한다.
- 제외: React redesign, search engine replacement, Tauri listener and shared server UI.

## 방법 선택
- 현재 순간: REST/MCP and retrieval consume v2 safe results; desktop UI still calls legacy search paths.
- 대상 언어·실행 단위: TypeScript/Rust desktop composition and search adapter audit.
- 지배적 위험: P0 completion claims UI parity without a migration path, or unnecessarily rewrites working desktop UX.
- 선택한 방법론·패턴: characterization audit before a bounded compatibility task.
- 검증 근거·종료 기준: identify exact desktop call chain and either a small bridge contract or a documented blocker/task.

## 검증
- [x] RED: UI v2 consumer parity is unproven.
- [x] GREEN: source/test audit identifies the minimal safe next action.
- [ ] REFACTOR: Not required: audit-only task.
- [x] DOCS: state/task evidence synchronized.
- [x] REVIEW: no UI redesign or macOS release-scope expansion.

## 결과
- 변경: 없음. audit만 수행했다.
- 테스트: Not run (source-characterization only).
- 문서: `.tasks/task041.md`에 실제 bridge의 선행 계약을 분리했다.
- 발견: `apps/desktop/src/tauri_discovery_transport.ts`는 `search_desktop_documents`를 호출하고, `apps/desktop/src-tauri/src/lib.rs`의 `DesktopDocumentSearchRuntime`은 legacy `SearchDocumentsUsecase`와 `DurableLocalSearchIndex`를 사용한다. 그 응답은 `document_id`, `path`, `score`를 포함하며 v2 public-safe schema와 호환되지 않는다.
- 결론: UI를 v2로 바꾸기 전에 local current-projection `KnowledgeSearchPort` 구현과 opaque resource/citation resolver 계약이 필요하다. v2는 선언과 fake tests만 있고 production adapter가 없으므로 TypeScript compatibility mapper만 추가하면 fail-closed access, opaque read navigation, pagination/revision 보장을 증명할 수 없다.
- 다음: task041에서 legacy index를 public UI에 노출하지 않는 local projection adapter와 desktop-safe mapper의 최소 계약을 TDD로 설계한다. React redesign, listener/shared server, search-engine 교체는 제외한다.
