# 작업 061: async heap measurement contract
Status: Complete

## 목표와 범위
- [x] profile measurement가 sync/async heap provider를 모두 허용한다.
- [x] baseline, 각 operation sample, dispose 이후 retained read를 모두 await한다.
- [x] rejected/invalid heap read에서도 dispose를 실행하고 안정적인 오류로 실패한다.
- 제외: native transport와 실제 scale operation.

## 검증
- [x] RED: async heap sample과 rejected heap read의 dispose 보장 테스트를 먼저 작성한다.
- [x] GREEN: heap port/read helper를 async로 최소 변경한다.
- [x] REFACTOR: clock은 sync 유지하고 heap 오류 정규화는 한 helper에 둔다.
- [x] DOCS: 내부 측정 계약 변경이므로 주요 문서 동기화는 불필요하다.
- [x] REVIEW: sample 수와 percentile 의미가 바뀌지 않았는지 확인한다.

## 결과
- 변경: heap read를 sync/async 공용 await contract로 변경하고 모든 실패를 정규화했다.
- 테스트: measurement/budget 9/9, desktop asset build PASS.
- 문서: Not required
- 위험/다음: actual collector가 native memory command와 renderer operations를 조립해야 한다.
