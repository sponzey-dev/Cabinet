# 작업 072: P1 Definition of Done evidence audit
Status: Completed

## 목표와 범위
- [x] P1 완료 조건을 source, test, benchmark 및 current package evidence와 대조해 완료·미완료·근거 부족을 구분한다.
- [x] 근거가 부족한 조건은 다음 최소 구현 작업으로 분해한다. 직접 근거가 없는 새 구현 gap은 발견되지 않았다.
- 제외: audit만으로 shared server, listener, identity, signing/notarization 또는 deferred platform scope를 활성화하지 않는다.

## 방법 선택
- 현재 순간: candidate selection과 current release regression evidence는 완료됐지만 P1의 projection lifecycle, recovery, backup/restore 및 cutover completion claim은 항목별 source-level 확인이 필요하다.
- 대상 언어·실행 단위: P1 Definition of Done, selected FTS5 composition, relevant tests/benchmarks, public project documents.
- 지배적 위험: 과거 evidence나 individual test pass를 P1 전체 완료로 과대 해석하는 것.
- 선택한 방법론·패턴: each DoD item maps to direct source/test/evidence; no evidence is recorded as a gap with a bounded follow-up task.
- 검증 근거·종료 기준: every DoD row has a precise result, direct evidence locations and a next action where incomplete; plan checkboxes change only when the direct evidence supports them.

## 검증
- [x] RED: unverified P1 DoD items cannot be marked complete from task history alone; each item was checked against its owning source/test/evidence.
- [x] GREEN: every DoD item has direct task/test/evidence references in `.tasks/plan.md`.
- [ ] REFACTOR: not applicable.
- [x] DOCS: plan/state and authoritative current-release documents reflect the audit result.
- [x] REVIEW: no deferred server, listener, identity, signing/notarization or platform scope is claimed complete.

## 결과
- 변경: no production code; P1 Definition of Done evidence was linked to its direct tests and current package results.
- 테스트: audit references include selected FTS5/runtime/recovery contracts, 932 TypeScript tests, retained full Rust workspace exit 0, unsigned package/binary smoke and package initial/restart UI smoke exit 0; `git diff --check` -> PASS.
- 문서: `.tasks/plan.md`, `.tasks/task072.md`, `.tasks/state.md`, `README.md`, `PROJECT.md`, `ROADMAP.md` and changed source index are synchronized.
- 위험/다음: P1 implementation plan is complete. A new phase must be explicitly planned before implementation; deferred shared server/listener/identity, signing/notarization, real user GUI approval and other platforms remain separate scopes.
