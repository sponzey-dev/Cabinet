# 작업 058: packaged scale report native 제출 계약
Status: Complete

## 목표와 범위
- [x] scale 측정 완료 payload를 native 경계에서 fail-closed 검증한다.
- [x] stage와 source/app fingerprint가 현재 process identity와 일치할 때만 통과시킨다.
- [x] profile 3개와 빈 finding 목록을 요구하고 안정적인 실패 코드를 반환한다.
- 제외: frontend 측정 실행과 실제 packaged app 구동.

## 검증
- [x] RED: stage mismatch, stale fingerprint, incomplete profile, finding 존재 실패 테스트를 먼저 작성한다.
- [x] GREEN: serializable request와 pure validation result, Tauri completion command를 최소 구현한다.
- [x] REFACTOR: native 출력은 숫자와 fingerprint만 허용하고 원문/경로를 출력하지 않는다.
- [x] DOCS: 공개 제품 동작 변경 없음. 주요 문서 동기화는 불필요하다.
- [x] REVIEW: disabled/다른 smoke stage가 scale report를 성공 처리할 수 없는지 확인한다.

## 결과
- 변경: pure completion validator와 `complete_packaged_topology_scale_smoke` command를 추가했다.
- 테스트: packaged contract 28/28, desktop binary 6/6.
- 문서: Not required
- 위험/다음: frontend runner가 실제 profile을 측정해 이 계약으로 제출해야 한다.
