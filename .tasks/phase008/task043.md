# 작업 043: Desktop TypeScript V2 Knowledge Search Transport Contract
Status: Completed

## 목표와 범위
- [x] `search_desktop_v2_knowledge`를 호출하는 TypeScript transport와 public-safe response validator를 추가한다.
- [x] validator가 raw `documentId`, `path`, workspace/storage/version locator를 v2 response에서 거부하게 한다.
- [x] 기존 navigator search transport 및 React model은 그대로 둔다.
- 제외: React search UI migration, opaque handle read navigation, listener/shared server.

## 방법 선택
- 현재 순간: Rust local IPC has v2-safe command, but desktop TypeScript has no typed consumer boundary.
- 대상 언어·실행 단위: `apps/desktop/src` transport and Node TypeScript tests.
- 지배적 위험: v2 result를 legacy navigator model에 억지로 맞추며 opaque reference를 internal ID/path처럼 사용하는 것.
- 선택한 방법론·패턴: additive transport and strict structural validator.
- 검증 근거·종료 기준: valid safe page is accepted; raw locator or malformed response fails closed; existing discovery transport tests remain green.

## 검증
- [x] RED: v2 transport contract tests
- [x] GREEN: transport/validator tests
- [x] REFACTOR: source index synchronization
- [x] DOCS: state/task synchronized
- [x] REVIEW: no UI redesign or new network listener

## 결과
- 변경: `tauri_v2_knowledge_search_transport.ts`가 v2 local IPC를 typed request로 호출하고 strict safe-page validator를 적용한다.
- 테스트: `node --experimental-strip-types --test apps/desktop/tests/tauri_v2_knowledge_search_transport_tests.ts` -> PASS (2); `git diff --check` -> PASS.
- 문서: desktop UI/Tauri source index를 갱신했다.
- 위험/다음: transport is intentionally not wired to React navigator. Opaque handle read navigation requires the v2 current-read resolver contract and must not be guessed from raw paths/IDs.
