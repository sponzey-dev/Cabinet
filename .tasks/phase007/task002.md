# 작업 002: 렌더러 상호작용 event와 command 경계
Status: Completed

## 목표와 범위
- [x] renderer가 내보내는 hover, activation, drag, context, background event를 vendor-independent 값으로 정의한다.
- [x] UI가 renderer에 전달하는 pan, zoom, fit, focus command와 입력 검증 계약을 정의한다.
- 제외: Sigma event wiring, React handler, DOM context menu, appearance preference

## 선행 결과
- Task 001에서 공통 interaction policy와 Global/Local/Summary/Canvas capability를 pure contract로 확정했다.
- 기존 `TopologyRendererAdapter`의 실제 동작과 Sigma 구현은 그대로 유지한다.

## 검증
- [x] RED: event/command 정상값과 비정상 좌표·배율·빈 node key 검증 테스트의 예상 실패 확인
- [x] GREEN: 기존 adapter를 깨지 않는 별도 command port와 validator 최소 구현
- [x] REFACTOR: renderer vendor/framework 타입이 계약에 유입되지 않는지 확인
- [x] DOCS: Not required - 사용자 동작은 아직 변경하지 않음
- [x] REVIEW: event/command가 내부 저장 ID나 DOM event를 외부로 전달하지 않는지 확인

## 결과
- 변경: 기존 adapter를 유지하면서 renderer event vocabulary, command port와 boundary validator를 추가했다.
- 테스트: export 부재 RED 확인 후 renderer/orchestrator 관련 20개 테스트 통과
- 문서: Not required
- 위험/다음: Sigma와 React wiring은 아직 기존 event만 사용한다. Phase 3 전까지 실제 UI 동작은 바뀌지 않는다.
