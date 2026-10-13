# 작업 020: Wikilink suggestion p95 execution classification
Status: Completed

## 목표와 범위
- [x] 10,000 document-title wikilink active-query/ranking p95를 기존 ≤100ms contract로 검증 가능한 실행 조건에서 확인한다.
- [x] Korean Unicode NFC matching, rank order, duplicate ambiguity and 8-item cap을 보존한다.
- 제외: search backend 변경, document model/API expansion, p95 limit or sample-count 완화, hidden global cache.

## 방법 선택
- 현재 순간: parallel aggregate의 p95 154.309ms와 focused suite p95 11.569ms가 달랐고, serial aggregate가 p95 12.104ms로 통과했다. 기능 회귀가 아닌 parallel Node test CPU contention이다.
- 대상 언어·실행 단위: TypeScript pure wikilink suggestion contract and aggregate test runner.
- 지배적 위험: host contention을 product algorithm regression으로 오인해 Unicode contract를 약화하거나 hidden cache를 넣는 것.
- 선택한 방법론·패턴: characterization; 기존 pure input/output contract를 보존하고 host-sensitive p95 aggregate를 explicit serial runner로 분류한다.
- 검증 근거·종료 기준: serial full desktop regression 970/970 pass와 p95 ≤100ms; behavior contract 변경 없음.

## 검증
- [x] RED: parallel aggregate에서 969/970, `p95_ms=154.309`으로 기준 실패를 재현했다.
- [x] GREEN: focused suite는 `p95_ms=11.569`으로 통과했고 behavior contract failure가 없었다.
- [x] REFACTOR: product source 변경 없이 serial aggregate를 실행해 `p95_ms=12.104`, 970/970 pass를 확인했다.
- [x] DOCS: Phase 4 aggregate command를 explicit serial runner로 plan에 동기화했다. source/test index는 책임 또는 public contract 변경이 없어 불필요하다.
- [x] REVIEW: ranking source를 변경하지 않았으며, document body/path/internal identity나 hidden mutable cache를 추가하지 않았다.

## 결과
- 변경: `.tasks/plan.md`의 host-sensitive TypeScript aggregate command에 `--test-concurrency=1`을 명시했다.
- 테스트: `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/*.ts` -> PASS (970/970; wikilink p95 12.104ms)
- 문서: plan/state/task 동기화 완료; source index 불필요.
- 위험/다음: Phase 4 third-party dependency/license·notice provenance는 별도 task로 남는다.
