# 작업 013: Typed Graph refresh request and coalescing policy
Status: Completed

## 목표와 범위
- [x] durable mutation 원인을 typed `GraphRefreshRequest`로 검증한다.
- [x] Global, active Local center, Home Summary 대상 결정을 하나의 순수 policy로 계산한다.
- [x] 같은 workspace의 연속 revision 요청을 최신 generation 하나로 coalesce한다.
- 제외: projection/Tauri 호출, React effect, 실제 mutation completion wiring

## 선행 결과
- Task 012는 refresh generation, stale callback, retry와 verified graph 보존 상태를 순수 전이로 고정했다.
- 현재 `refreshVisibleKnowledgeSurfaces`는 visible route 하나만 갱신해 세 surface 일관성을 보장하지 못한다.

## 검증
- [x] RED: cause별 대상, active local, center 삭제, same revision dedupe, newer arrival coalescing, invalid identity 테스트
- [x] GREEN: request factory, decision policy, immutable queue state 최소 구현
- [x] REFACTOR: route/React/Tauri 의존 없이 document identity를 사용자 표현과 분리
- [x] DOCS: Not required - plan의 GraphRefreshContract를 그대로 구현
- [x] REVIEW: mutation 성공 전 호출 경로와 title/path/body가 request에 포함되지 않는지 확인

## 결과
- 변경: typed refresh cause/request/target decision과 immutable revision queue 추가
- 테스트: Graph/topology TypeScript 회귀 91/91 PASS, focused 5/5 PASS
- 문서: Not required
- 위험/다음: projection 완료 결과가 durable source revision을 아직 반환하지 않는다.
