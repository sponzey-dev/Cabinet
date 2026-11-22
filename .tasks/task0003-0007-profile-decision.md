# Capture 시간 검사 build 분류 결정안

상태: 사용자 권장안 승인·검증 완료. debug 기능17PASS/시간1개 release-only, release18PASS/0ignored·p95291ms. 상세 증거는 [진행 문서](task0003-0007.md)에 연결한다.

사용자 응답: “권장안 적용: release 성능 검사 필수, debug 기능 검사 유지”.

- 기준 문서: `.docs/architecture/quality-targets.md`는 release optimized/serial 측정, QUAL-09의20warmup/200samples·p95≤300ms를 요구한다. phase030/task063의 기존 직접 명령도 release suite다.
- 현재 결과: source9e42d9ce에서 release59231 18PASS/p95242ms, debug74812 311ms FAIL와 단독62402 323ms FAIL. 두 debug 결과와 diagnostic200개씩은 보존한다.
- 차이: 현재 시간 테스트가 debug 기본 회귀에도 무조건300ms를 요구한다. 기능17개와 시간1개가 한 suite에 있다.
- 권장 변경: [제안 diff](task0003-0007-profile-proposal.patch)처럼 debug에서 시간 검사 한 개만 release-only로 명시하고, 기존 release 명령에서는18개 모두 그대로 필수 실행한다. 함수·fixture·표본·300ms·내구성/복구 계약은 바꾸지 않는다.0015의 ignored 분류와0017의 실제 release 실행을 함께 대조한다.
- 대안: 현행을 유지해 debug에서도300ms를 필수로 하고 추가 최적화를 계속한다.
- 적용: 승인한 제안 diff의 `cfg_attr(debug_assertions, ignore=...)` 한 줄만 추가했다. debug 실패는 당시 실제 결과로 보존한다. 기능17개와 release18개 실행 결과는 진행 문서에 남기고0015/0017에서 다시 대조한다.
