# 작업 014: Projection completion durable revision
Status: Completed

## 목표와 범위
- [x] projection worker 성공 뒤 freshness readback으로 ready 상태와 current revision을 검증한다.
- [x] 완료 결과가 `GraphRefreshRequest`에 사용할 durable source revision을 반환한다.
- [x] stale/failed/mismatched readback은 Completed로 표시하지 않는다.
- 제외: React refresh 실행, cause 선택, mutation call-site 변경

## 선행 결과
- Task 013은 source revision이 있는 typed refresh request만 허용한다.
- 현재 projection synchronizer는 worker count만 보고 Completed를 반환해 durable readback revision이 없다.

## 검증
- [x] RED: ready readback, stale readback, blank revision, transport failure와 호출 순서 테스트
- [x] GREEN: freshness port 호출과 validated completion output 최소 구현
- [x] REFACTOR: projection adapter는 I/O만, completion 판정은 synchronizer에 유지
- [x] DOCS: Not required - existing projection completion 계약의 내부 강화
- [x] REVIEW: version identity가 로그나 사용자 error에 포함되지 않는지 확인

## 결과
- 변경: worker 성공 뒤 ready freshness/current revision durable readback 추가
- 테스트: projection/Graph/topology 회귀 109/109 PASS
- 문서: Not required
- 위험/다음: typed refresh request를 실행하는 coordinator와 call-site wiring이 필요하다.
