# 작업 051: orchestrator lifecycle session adapter
Status: Completed

## 목표와 범위
- [x] 실제 TopologyVisualOrchestrator의 renderer/layout/timeline scheduler를 한 route session으로 조립한다.
- [x] renderer model·camera fingerprint와 live resource count를 collector port로 노출한다.
- 제외: 실제 Sigma canvas/WebView profile과 scale report 전체 시간 측정.

## 검증
- [x] RED: session module 부재로 adapter test가 실패함을 확인했다.
- [x] GREEN: 추적 wrapper와 session adapter의 최소 구현을 작성했다.
- [x] REFACTOR: digest·resource tracker를 작은 adapter로 분리하고 재검증했다.
- [x] DOCS: 공개 동작 변경 없음. 주요 문서 동기화는 불필요하다.
- [x] REVIEW: 내부 key가 evidence에 반환되지 않고 dispose가 idempotent함을 확인했다.

## 결과
- 변경: orchestrator session과 renderer/layout/timeline live-resource 추적 adapter를 추가했다.
- 테스트: adapter/lifecycle/orchestrator/timeline 21/21, desktop asset build, diff check PASS.
- 문서: Not required; 공개 제품 계약은 바뀌지 않았다.
- 위험/다음: WebView/Sigma profile과 query/layout/interaction/memory 측정 evidence가 남았다.
