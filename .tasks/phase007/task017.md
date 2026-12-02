# 작업 017: Authoritative Global Graph automatic completion
Status: Completed

## 목표와 범위
- [x] Global query가 opaque cursor를 controller 내부에서 `complete=true`까지 자동 순회한다.
- [x] continuation 중 snapshot change는 mixed graph를 버리고 첫 page부터 한 번 재시작한다.
- [x] repeated cursor/page bound/capacity는 explicit incomplete/failed 상태로 종료한다.
- 제외: loading progress UI, p95 benchmark, renderer/layout 변경

## 선행 결과
- Task 011은 same-revision merge와 complete/cursor invariant를 제공한다.
- root는 현재 한 page loader만 호출해 전체 workspace 결과를 수동 버튼에 의존한다.

## 검증
- [x] RED: multi-page isolated node, snapshot restart, repeated cursor와 page safety bound 테스트
- [x] GREEN: bounded completion loader와 root 사용 최소 변경
- [x] REFACTOR: cursor/revision 해석을 controller 밖으로 노출하지 않고 기존 single-page helper 재사용
- [x] DOCS: Not required - 기존 전역 지도 완전성 목표 구현
- [x] REVIEW: incomplete를 Ready complete로 표시하지 않고 내부 cursor가 사용자 error에 포함되지 않는지 확인

## 결과
- 변경: bounded auto-pagination, one snapshot restart, cursor/page guards와 unique count
- 테스트: UI build PASS, Graph/projection/topology/route 회귀 139/139 PASS
- 문서: Not required
- 위험/다음: 정상 index fixture의 Global query p95 300ms 증거가 필요하다.
