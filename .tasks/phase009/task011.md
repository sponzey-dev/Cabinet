# 작업 011: Durable asset search projection work adapter
Status: Completed

## 목표와 범위

- [x] typed asset search work queue port를 local durable adapter로 구현해 restart 후 pending/retry work를 readback한다.
- [x] malformed/unsupported persisted record가 fail-closed error로 매핑되는 것을 integration test로 고정한다.
- 제외: import/archive composition, worker execution, asset FTS schema/query and production wiring.

## 방법 선택

- 현재 순간: task010 port는 있지만 adapter가 없어 asset metadata handoff가 process restart에 견디지 못한다.
- 대상 언어·실행 단위: adapters local durable work repository, filesystem-bound integration tests.
- 지배적 위험: document work 파일 format과 asset identity를 섞거나 corrupt durable state를 success처럼 읽는 것.
- 선택한 방법론·패턴: TDD, separate versioned record schema, atomic replace semantics.
- 검증 근거·종료 기준: enqueue/readback/replace/list survives a new repository instance and corrupt records fail closed.

## 검증

- [x] RED: restart/corruption integration test.
- [x] GREEN: durable asset work repository adapter.
- [x] REFACTOR: versioned checksum encode/decode helpers와 atomic replace path를 focused regression으로 정리했다.
- [x] DOCS: source index·task/state 동기화.
- [x] REVIEW: no raw metadata/path logging, document work format reuse or composition switch.

## 결과

- 변경: `DurableAssetSearchProjectionWorkRepository`가 asset-specific versioned checksum record를 atomic write하고 exact identity/state guard로 read/replace/list 한다.
- 테스트: durable asset work adapter 2 PASS.
- 문서: adapters source index 동기화.
- 위험/다음: lifecycle handoff and worker remain separate.
