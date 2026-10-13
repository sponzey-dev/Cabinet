# 작업 051: Desktop TypeScript V2 Current and Related Transport
Status: Completed

## 목표와 범위
- [x] additive TypeScript callers and strict validators for v2 current-read/related IPC를 만든다.
- [x] current/related response에서 raw ID/path/workspace/version locator를 fail-closed 거부한다.
- [x] existing legacy navigator UI remains unchanged.
- 제외: React UI migration, handle route navigation, listener/shared server.

## 방법 선택
- 현재 순간: Rust IPC offers safe current-read/related, but TypeScript transport exposes v2 search only.
- 대상 언어·실행 단위: `apps/desktop/src` and Node TypeScript contract tests.
- 지배적 위험: current Markdown or opaque references leaking into legacy navigator models, or accepting raw locators from malformed native responses.
- 선택한 방법론·패턴: additive typed transport with structural fail-closed validators.
- 검증 근거·종료 기준: safe native shapes accepted; unsafe/malformed shapes rejected; existing transport tests remain green.

## 검증
- [x] RED: current/related transport tests
- [x] GREEN: strict transport validators
- [x] REFACTOR: source index/docs
- [x] DOCS: state/task synchronized
- [x] REVIEW: no UI rewrite or network listener

## 결과
- 변경: v2 local TypeScript transport now calls search/current-read/related IPC and validates only public-safe structures.
- 테스트: `node --experimental-strip-types --test apps/desktop/tests/tauri_v2_knowledge_search_transport_tests.ts` -> PASS (3); `git diff --check` -> PASS.
- 문서: desktop source index를 갱신했다.
- 위험/다음: transports are intentionally additive; legacy navigator remains separate. task052 re-runs P0 cross-document validation rather than claiming plan completion.
