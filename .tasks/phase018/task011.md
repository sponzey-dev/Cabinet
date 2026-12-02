# 작업 011: current-only 삭제와 공유 asset 보존
Status: Completed

## 목표와 범위
- [x] Delete command는 exact expected-current version을 요구하고 stale conflict에서 current state를 보존한다.
- [x] 성공 시 current pointer/projection만 제거하고 history와 다른 문서가 참조하는 asset metadata·원본 bytes를 보존한다.
- [x] runtime 재구성 뒤 삭제 문서는 current 조회에서 not-found이며 나머지 asset 참조는 계속 조회된다.
- 제외: fan-out failure/retry, Graph/Home/UI selection refresh (후속 slice), package receipt.

## 방법 선택
- 현재 순간: usecase delete는 version history port를 받지 않고 `DocumentDeleted` event를 낸다. Tauri runtime has expected-version delete and restart tests; shared asset delete preservation test is indexed separately.
- 대상 언어·실행 단위: Rust usecase, Tauri local mutation/query/assets runtime tests.
- 지배적 위험: current delete가 과거 version history 또는 다른 문서가 소유한 공유 asset을 cascade-delete할 수 있다.
- 선택한 방법론·패턴: guard/no-write와 current-only/readback/asset-preservation characterization suites를 synthetic store에서 실행; uncovered behavior만 TDD로 수정한다.
- 검증 근거·종료 기준: stale conflict causes no current write; successful delete leaves no current pointer after runtime reopen, preserves history, and retains exact shared asset bytes and surviving reference.

## 검증
- [x] BASELINE: usecase delete guard/outcome and isolated Tauri stale/success/shared-asset restart assertions inspected and passed.
- [x] GREEN: no defect found; stale version preserves current, success removes current only, and surviving shared reference retains exact original bytes.
- [x] REFACTOR: Not required; delete and asset lifecycle remain separate.
- [x] DOCS: Not required: current-only ownership contracts and source indexes did not change.
- [x] REVIEW: 5 focused tests pass; targeted `git diff --check` passes.

## 결과
- 변경: Production behavior unchanged; current-only deletion, stale no-write and shared asset/history preservation are verified.
- 테스트: usecase delete 3/3; guarded delete restart 1/1; deleting document with shared asset/history restart 1/1 — 5/5 PASS.
- 문서: Not required: no public behavior or ownership boundary changed; `git diff --check` PASS.
- 위험/다음: fan-out `RecoveryRequired` retry remains for task012; saved-only identity-safe UI close and Graph/Home refresh remains for a later task.
