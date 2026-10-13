# 작업 027: Immutable V1 Knowledge Field Golden
Status: Completed

## 목표와 범위
- [x] v1 search/current/related public field order와 values를 deterministic golden representation으로 고정한다.
- [x] golden이 path/internal ID/version pointer/write field를 포함하지 않음을 검증한다.
- 제외: HTTP serializer dependency, listener, v2 field change, current response model mutation

## 방법 선택
- 현재 순간: v1 server DTO has safe accessors and schema field tests but no owned wire serializer or byte-level golden.
- 대상 언어·실행 단위: server adapter contract fixture
- 지배적 위험: server/core interior에 JSON framework contract를 끌어들이거나 transport framing과 public DTO mapping을 혼합하는 것
- 선택한 방법론·패턴: adapter-local canonical field/value golden rendering over existing safe DTO accessors; no new external dependency
- 검증 근거·종료 기준: representative v1 search/current/related outputs render deterministic goldens whose exact fields and exclusion policy are asserted.

## 검증
- [x] RED: missing renderer module caused golden contract test compile failure
- [x] GREEN: deterministic search/current/related golden and focused v1 mapper regressions pass
- [x] DOCS: closest server source index updated
- [x] REVIEW: v1 DTO/schema fields remain immutable; no listener or serialization framework added

## 결과
- 변경: adapter-local `V1KnowledgeGoldenRenderer`, read-only item accessors, exact golden fixture
- 테스트: golden -> PASS (1); v1 search/current/related mapper suites -> PASS (6+ignored1, 3, 4)
- 문서: `crates/cabinet-server/src/source.md` updated
- 위험/다음: Phase 1 cursor tamper/stale continuation과 concurrent document/asset mutation evidence를 current platform tests against the plan acceptance criteria로 inspect한다.
