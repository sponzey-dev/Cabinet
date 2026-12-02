# 작업 042: Additive Desktop V2 Knowledge Search Command Contract
Status: Completed

## 목표와 범위
- [x] local trusted desktop context에서 `SearchKnowledgeUsecase`와 local v2 projection adapter를 조립하는 additive command mapper를 만든다.
- [x] desktop-safe response는 public v1 search-page fields만 제공하고 `path`, `document_id`, workspace locator, storage/version locator를 직렬화하지 않는다.
- [x] 기존 `search_desktop_documents` legacy command와 현재 React navigator UX는 변경하지 않고 characterization coverage를 유지한다.
- 제외: React migration, legacy command 삭제, opaque resource read-navigation UI, Tauri listener/shared server/identity.

## 방법 선택
- 현재 순간: local v2 `KnowledgeSearchPort` implementation은 준비됐지만 desktop boundary는 legacy DTO만 노출한다.
- 대상 언어·실행 단위: Rust desktop composition/DTO mapper tests.
- 지배적 위험: public-safe v2 command에 raw locator를 섞거나 trusted access context를 UI payload에서 만들거나 working legacy search flow를 변경하는 것.
- 선택한 방법론·패턴: additive local command mapper; trusted context is composition-owned and usecase remains the scope gate.
- 검증 근거·종료 기준: RED/GREEN tests show v2 response field allow-list and access denial; legacy command contract test remains green.

## 검증
- [x] RED: desktop v2 command contract tests
- [x] GREEN: command mapper/composition tests
- [x] REFACTOR: source index and DTO names
- [x] DOCS: state/task/source.md synchronized
- [x] REVIEW: no UI rewrite, listener or shared-server claim

## 결과
- 변경: `search_desktop_v2_knowledge` local IPC와 `DesktopV2KnowledgeSearchRuntime`을 추가했다. Trusted context는 runtime composition에서만 생성되며 request는 query/sources/limit/cursor만 가진다.
- 테스트: v2 runtime public-field allow-list -> PASS; legacy desktop search runtime -> PASS; `cargo check -p cabinet-desktop-shell --locked --offline`, `cargo fmt`, `git diff --check` -> PASS.
- 문서: `apps/desktop/src-tauri/src/source.md`를 추가했다.
- 위험/다음: React transport는 아직 additive v2 command를 호출하지 않는다. task043에서 TypeScript transport DTO validation을 추가하되 legacy navigator model로의 무리한 매핑은 하지 않는다.
