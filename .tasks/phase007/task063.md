# 작업 063: actual packaged topology scale gate
Status: Complete

## 목표와 범위
- [x] current source와 packaged app artifact SHA-256을 계산한다.
- [x] 실제 macOS Tauri WebView에서 1k/5k/10k measured report를 생성한다.
- [x] 고정 performance/memory/lifecycle budget과 native completion gate를 통과시킨다.
- 제외: 수동 UX 10항목과 최종 문서 동기화.

## 검증
- [x] RED: `hover_p95_10000`, `settings_p95_10000`과 transient refresh 실패를 재현했다.
- [x] GREEN: budget을 유지하고 layout 입력 재사용과 10k 부분 refresh를 구현했다.
- [x] REFACTOR: 측정 resource dispose와 안정 오류 코드 경계를 유지했다.
- [x] DOCS: 통과 결과와 지문을 이 작업 기록에 남겼다.
- [x] REVIEW: 실제 release `.app` WebView 결과만 completion gate로 사용했다.

## 결과
- 변경: 대규모 hover는 원본 graph를 변경하지 않는 reducer/partial `scheduleRefresh`로 제한했고, force 재적용은 immutable layout topology를 재사용한다. 측정 실패는 민감 정보 없는 안정 stage code로 분류한다.
- 테스트: 관련 Node 30/30 PASS, desktop asset build PASS, Tauri release bundle PASS.
- 패키지 증거: source `f9471abc93f13dd43ef54bf133fd6d7a194d77c45474fb38942809578cf7e27c`, app `ced3f0166706825b993cd4fdd8e426739284c1619eb9c2984782aec233acc5a0`, profile 3, finding 0.
- 위험/다음: 전체 자동 회귀를 실행한 뒤 동일 패키지의 사용자 흐름을 검증한다.
