# 작업 006: Durable Current Recent-Changes Projection
Status: Completed

## 목표와 범위
- [x] document/asset current state와 change ordering을 함께 보존하는 durable recent-changes projection을 정의·구현한다.
- [x] deleted/stale/history-only candidate를 fail-closed하고 optimistic current snapshot readback이 통과한 page만 만든다.
- 제외: Home projection 재사용, version-history/audit scan, REST/MCP mapper와 listener 구현

## 방법 선택
- 현재 순간: Home projection은 public freshness/cursor/timestamp authority가 아니며 existing projection work에는 ordering timestamp가 없다. FTS5 worker도 current version을 index에 반영할 뿐 recent-change write contract를 호출하지 않는다.
- 대상 언어·실행 단위: adapter durable projection + platform public port adapter
- 지배적 위험: current catalog와 change feed를 별도 시점에 읽어 stale/deleted resource를 반환하는 것
- 선택한 방법론·패턴: TDD durable record with opaque mapping/current revision → snapshot query adapter → stale/deleted fail-closed tests
- 검증 근거·종료 기준: change ordering/cursor tamper/current revision mismatch/deleted candidate가 adapter tests에서 fail-closed함을 증명한다.

## 검증
- [x] RED: projection work restart에서 canonical change time 유실 test
- [x] GREEN: schema 3 durable work record, write-side port와 current-version-guarded writer
- [x] REFACTOR: FTS5 revision, durable change marker와 returned catalog record readback으로 optimistic snapshot guard를 추가하고 ordering/revision mapping 정리
- [x] DOCS: adapter/platform source index 갱신
- [x] REVIEW: Home DTO/history/audit/path/internal ID/public timestamp fabrication 비의존 확인

## 결과
- 변경: `ProjectionWorkIdentity`가 optional canonical change time을 갖고 durable work repository schema 3이 이를 재시작 뒤에도 보존한다. `KnowledgeRecentChangesProjectionPort`와 current-version-guarded writer가 timestamp 없는 write를 거부한다. FTS5 adapter는 current document와 선택적 current asset catalog를 통해 durable records를 safe opaque resource로 해결하고, timestamp순으로 병합한다. 이어지는 페이지는 FTS5 source revision과 offset을 opaque cursor에 결속해 malformed/tampered/stale cursor를 거절하며, FTS5·change directory·returned catalog readback이 하나라도 달라지면 result를 공개하지 않는다.
- 테스트: focused recent-changes tests PASS (2), platform deterministic concurrent-change unit test PASS (1), durable change marker tests PASS (5)
- 문서: domain/adapters/ports/usecases/platform source index 갱신
- 위험/다음: public transport mapper와 application composition은 별도 task에서 이 port를 사용해야 한다.
