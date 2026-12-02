# 작업 003: current/history와 문서 diff 현재 source 검증
Status: Completed

## 목표와 범위
- [x] 현재 문서 조회와 paginated history 조회가 서로 다른 authority/query 경계를 사용하며 current read는 history를 scan하지 않는다.
- [x] current↔version 및 version↔version diff가 삽입·삭제·교체·동일 내용·빈 문서·긴 줄·한글/Unicode에서 결정적이며 한 줄 삽입 이후의 동일 행을 오인하지 않는다.
- 포함: Phase 3의 REQ-05/07 history/current/diff 흐름과 해당 usecase·adapter·Tauri 경계.
- 제외: restore apply/recovery와 complete delete(후속 task), 첨부 수명주기(Phase 4), UI 재설계와 package receipt.

## 방법 선택
- 현재 순간: Phase 2에서 current document read/restart를 검증했다. Usecase `src/source.md`는 neighboring usecase tests를 소유하고 있고 Platform `src/source.md`는 query/diff benchmark tests를 명시한다; 해당 test-owner map에 필요한 rows를 추가했다.
- 대상 언어·실행 단위: Rust `cabinet-usecases` diff contracts, adapter query/read boundary, Tauri `document_diff_runtime_tests`/`document_query_runtime_tests`; synthetic revision bodies and temporary stores.
- 지배적 위험: sequence diff가 단일 줄 삽입을 후속 동일 행 전체의 삭제/추가로 부풀리거나 current/history 조회가 잘못된 authority를 읽는 것.
- 선택한 방법론·패턴: nearest source indexes를 읽고 current source/test를 직접 대조한다. 기존 결함은 exact regression의 RED부터 시작해 최소 수정; source/test owners are kept in the existing crate source indexes.
- 검증 근거·종료 기준: targeted usecase/adapter/Tauri suites pass; current-vs-history I/O bounds and diff fixtures are asserted; relevant source indexes/PROJECT rows remain accurate; `git diff --check` clean.

## 검증
- [x] BASELINE: current/history/diff source and owning tests directly inspected; current read uses the current repository, history uses bounded page input, and each authoritative diff reads only its requested revisions.
- [x] GREEN: usecase 30/30, adapter 14/14, Tauri diff/query 12/12, query benchmark 1/1 and standard diff benchmark 1/1 passed on current source.
- [x] REFACTOR: Not required; no functional defect or separable cleanup was exposed.
- [x] DOCS: `crates/cabinet-usecases/src/source.md` indexes the neighboring diff/query contract tests; PROJECT REQ-05/07 and current status in README/ROADMAP/SCHEDULE/plan were synchronized. Platform source index already names both benchmark owners; no artifact receipt was produced.
- [x] REVIEW: insertion/Unicode/long-line/deletion/empty/trailing-newline fixtures, explicit pointer/version read bounds, current-vs-history separation, clean p95 budget and repository diff-check passed.

## 결과
- 변경: No runtime code change was needed; existing current-source contracts met this task. Updated the relevant usecase test-owner index and status evidence.
- 테스트: usecase 30/30; adapter 14/14; Tauri diff/query 12/12; Release query p95 50-document fixture (20 samples), current/history 0.095/0.240ms; standard 1,024-line diff p95 current↔version/version↔version/restore-preview 0.159/0.141/0.169ms (5 warmups/20 samples). All ≤300ms.
- 문서: `crates/cabinet-usecases/src/source.md`, PROJECT REQ-05/07, README, ROADMAP, SCHEDULE and `.tasks/plan.md` synchronized. No source/app/DMG receipt was created.
- 위험/다음: Query performance fixture is small (50 documents, 20 samples) and first-page history; it is not release-scale/deep-history certification. Next: expected-current restore preview/apply and failure recovery.
