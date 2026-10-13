# 작업 062: packaged topology operation collector
Status: Complete

## 목표와 범위
- [x] 실제 Sigma host, topology mapping, layout, hover, pan, settings, resize를 측정 operation으로 조립한다.
- [x] native memory invoke와 browser error/rejection 관찰을 profile measurement에 연결한다.
- [x] 1k/5k/10k lifecycle evidence와 profile 결과를 current fingerprints report로 조립한다.
- 제외: packaged app 실행 및 budget tuning.

## 검증
- [x] RED: injected renderer/layout로 operation 호출, canvas 관찰, dispose와 오류 listener 정리 테스트를 먼저 작성한다.
- [x] GREEN: collector와 측정 session을 최소 구현한다.
- [x] REFACTOR: fixture/query/DOM/native ports를 명시적 adapter로 분리한다.
- [x] DOCS: 실제 evidence 생성 전이므로 주요 문서 완료 표시는 하지 않는다.
- [x] REVIEW: raw node label/identity/error가 report에 포함되지 않는지 확인한다.

## 결과
- 변경: actual operation session, lifecycle/profile collector와 default smoke 연결을 추가했다.
- 테스트: scale collector/operations/smoke 포함 34/34, desktop asset build PASS.
- 문서: Not required
- 위험/다음: actual packaged WebView에서 고정 budget과 resource cleanup을 통과하는지 측정해야 한다.
