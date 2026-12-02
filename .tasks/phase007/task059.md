# 작업 059: frontend ScaleEvidence orchestration
Status: Complete

## 목표와 범위
- [x] packaged smoke dispatcher가 `scaleEvidence`를 독립 runner로 전달한다.
- [x] runner는 native identity를 읽고 측정 report를 고정 validator로 검증한 뒤 native completion command에 제출한다.
- [x] identity/측정/검증 실패도 finding을 포함한 실패 제출로 수렴시킨다.
- 제외: 실제 browser operation과 native heap adapter 구현.

## 검증
- [x] RED: scale mode dispatch, valid report 제출, stale/failed report 제출 테스트를 먼저 작성한다.
- [x] GREEN: 주입 가능한 scale collector와 completion payload mapper를 최소 구현한다.
- [x] REFACTOR: 일반 smoke 거대 흐름과 scale orchestration을 별도 module로 분리한다.
- [x] DOCS: 공개 동작 변경 없음. 주요 문서 동기화는 불필요하다.
- [x] REVIEW: normal/기존 smoke 모드와 scale 측정이 섞이지 않는지 확인한다.

## 결과
- 변경: scale orchestration module과 smoke `scaleEvidence` dispatch를 추가했다.
- 테스트: scale/packaged smoke 32/32, desktop asset build PASS.
- 문서: Not required
- 위험/다음: 기본 collector는 fail-closed 상태이며 actual WebView operations와 heap source가 필요하다.
