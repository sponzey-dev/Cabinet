# 작업 007: current/history query와 diff 입력 경계
Status: Completed

## 목표와 범위
- [x] current document read, paginated history, current↔version diff, version↔version diff가 서로 분리된 query path를 사용하는지 확인한다.
- [x] sequence diff의 중간 삽입·삭제·교체·한글/Unicode·긴 줄 결과와 bounded error outcome을 current source에서 검증한다.
- 제외: restore write/recovery (후속 slice), UI 재설계, package receipt.

## 방법 선택
- 현재 순간: usecase/source indexes에 독립 history/diff query 계약이 있고 focused domain/usecase/native runtime test들이 구현되어 있으나 이 활성 계획 기준 재실행은 아직 없다.
- 대상 언어·실행 단위: Rust domain/usecase, desktop Tauri runtime/integration.
- 지배적 위험: diff 종류 혼합이 전체 history scan이나 잘못된 snapshot 선택·pointer write를 일으키거나, 중간 삽입 이후 동일 행을 모두 변경으로 보일 수 있다.
- 선택한 방법론·패턴: 기존 current-source characterization suites를 실행해 read counts, pointer behavior, bounded output과 sequence alignment를 확인하고 실패에만 테스트 우선 수정한다.
- 검증 근거·종료 기준: pure diff, paginated history, authoritative query executor, temporary-store desktop runtime results가 각각 계약에 일치.

## 검증
- [x] BASELINE: domain target, line sequence, paginated history, authoritative diff executor and isolated native query/diff runtime assertions inspected and passed.
- [x] GREEN: no defect found; current↔version reads current plus the selected snapshot, version pairs read only the requested snapshots, and neither pair query writes current pointers.
- [x] REFACTOR: Not required; existing ports and usecases already isolate current/history reads.
- [x] DOCS: Not required: public query/result contracts and source ownership did not change; tests match existing `source.md` responsibilities.
- [x] REVIEW: 43 Rust tests pass; `git diff --check` confirms no out-of-scope change.

## 결과
- 변경: Production behavior unchanged; current/history and diff path contracts are confirmed by active-plan current-source tests.
- 테스트: domain 8/8, usecase 23/23, Tauri query/diff runtime 12/12 (43/43 total) PASS. History is paginated; diff suites cover deterministic middle insert/delete/replace/Unicode/long-line behavior.
- 문서: Not required: no public behavior or source boundary changed; `git diff --check` PASS.
- 위험/다음: restore preview/apply and failure/restart recovery remain unverified in this active plan.
