# 작업 013: Asset search projection worker
Status: Completed

## 목표와 범위

- [x] durable asset search work를 current asset metadata의 FTS5 upsert/delete로 처리하고 idempotent state transition을 보장한다.
- [x] archive/delete tombstone이 asset 검색 후보를 제거하는 adapter contract를 focused test로 고정한다.
- 제외: mixed ranking, external asset read API, generation cutover와 UI composition.

## 방법 선택

- 현재 순간: task012이 import/archive/delete의 typed durable work를 남기지만 queue worker는 FTS5 asset projection을 갱신하지 않는다.
- 대상 언어·실행 단위: Rust asset projection worker, metadata catalog and selected FTS5 adapter boundary.
- 지배적 위험: stale asset metadata를 query-time catalog scan으로 보완하거나 tombstone 처리 실패를 성공으로 전이하는 것.
- 선택한 방법론·패턴: TDD, explicit work state machine, catalog reader and index writer ports.
- 검증 근거·종료 기준: upsert/delete work는 one indexed asset mutation만 만들고 retry/duplicate/corrupt input은 fail-closed state를 남긴다.

## 검증

- [x] RED: typed worker와 FTS5 asset projection contract의 compile/test failure.
- [x] GREEN: current-record-only worker와 FTS5 projection writer/query implementation.
- [x] REFACTOR: writer port로 engine I/O를 분리하고 local legacy index도 같은 contract를 구현했다.
- [x] DOCS: ports/adapters/usecases/platform source index와 task/state 동기화.
- [x] REVIEW: query-time catalog scan, raw metadata logging, engine type의 usecase/public DTO 누출 없음.

## 결과

- 변경: typed worker가 durable asset work를 state transition하며 canonical metadata를 typed writer로 upsert/delete한다. FTS5는 asset metadata 전용 table을 사용하고 archive/delete tombstone은 candidate를 제거한다.
- 테스트: worker 3, FTS5 adapter 10, local asset index 3 PASS.
- 문서: ports/adapters/usecases/platform source index 동기화.
- 위험/다음: enqueue 실패의 durable recovery record와 generation cutover remain later.
