# 작업 003: Current Recent Changes Contract
Status: Completed

## 목표와 범위
- [x] current document/asset change만 반환하는 bounded recent-changes port/usecase를 정의한다.
- [x] opaque resource, safe change kind/time/revision/cursor와 Query scope를 계약으로 고정한다.
- 제외: Home UI DTO 재사용, history/audit scan, REST/MCP mapper와 durable adapter 구현

## 방법 선택
- 현재 순간: Home recent-change projection은 internal document ID와 summary만 제공하며 public freshness/cursor contract가 없다.
- 대상 언어·실행 단위: Rust ports/usecases public query contract
- 지배적 위험: version history 또는 Home UI DTO를 public API authority로 승격하는 것
- 선택한 방법론·패턴: TDD bounded page/usecase fake → current-only error mapping → future durable projection seam
- 검증 근거·종료 기준: Query scope, cursor/limit, stale/deleted errors와 safe DTO-only result가 unit tests로 증명된다.

## 검증
- [x] RED: missing recent-changes port/usecase contract test
- [x] GREEN: port/usecase와 safe value objects
- [x] REFACTOR: opaque cursor/resource/revision validation과 error mapping 정리
- [x] DOCS: ports/usecases source index 갱신
- [x] REVIEW: Home DTO/history/audit/body/internal ID 비의존 확인

## 결과
- 변경: `knowledge_recent_changes` port와 `list_recent_knowledge_changes` usecase를 추가했다. `Query` scope를 port I/O 전에 강제하고, current-safe change kind만 허용한다.
- 테스트: `cargo test -p cabinet-usecases --test list_recent_knowledge_changes_tests --locked --offline` -> PASS (3)
- 문서: ports/usecases source index 갱신
- 위험/다음: current snapshot과 revision을 원자적으로 읽는 durable projection adapter가 필요하다.
