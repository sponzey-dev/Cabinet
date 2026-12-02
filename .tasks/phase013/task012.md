# 작업 012: packaged UI 첫 문서 생성 간헐 실패 진단·수정
Status: Blocked

## 목표와 범위
- [ ] Phase 3/F8: `PHASE012_PACKAGED_UI_DOCUMENT_CREATE_FAILED`를 action readiness, focus/activation, authoring readback 중 안전한 substage로 분리해 재현한다.
- [ ] 확인된 원인의 최소 수정 후 같은 source/app/DMG receipt에서 initial→restart→REST를 안정적으로 통과시킨다.
- 제외: 문서 저장 모델 변경, 전체 UI 재설계, timeout 무근거 증가, clean-machine 승인.

## 방법 선택
- 현재 순간: 같은 app digest의 통과·실패를 추적해 실제 focus substage 실패를 재현했다. 현재 macOS session은 `loginwindow` 전면, 잠금 값 `1`이므로 packaged GUI 최종 재검증은 불가능하다.
- 대상 언어·실행 단위: desktop TS packaged smoke presentation adapter, 필요 시 Tauri report DTO/error mapping; native no-rebuild probe.
- 지배적 위험: 잠긴 세션의 focus 실패·무표식 timeout을 제품 결함 또는 수정 성공으로 오판하거나 timeout 뒤 임시 앱을 방치함.
- 선택한 방법론·패턴: substage characterization RED → bounded code mapping → focus 준비 대기 TDD, direct child hard-timeout TDD. 세션 잠금 해제 뒤 fresh receipt로 실제 재검증.
- 검증 근거·종료 기준: 세 substage fixture와 실제 focus failure code, 집중 UI/Rust/probe tests, 잠금 해제된 fresh receipt의 serial probe 및 관련 회귀가 같은 fingerprint에서 통과.

## 검증
- [x] RED: action/focus/readback 세 substage와 늦게 잡히는 focus·timeout 출력 제한 실패 재현.
- [ ] GREEN: focus 준비 대기·hard timeout의 TS 49/Rust 29개 집중 테스트 통과; 잠금 해제 상태의 실제 GUI 재검증 대기.
- [x] REFACTOR: Not required; 기존 smoke state/report 경계를 유지한다.
- [x] DOCS: desktop/tool/test source.md, MVP_RELEASE의 artifact별 통과·실패·잠금 조건, plan 동기화.
- [ ] REVIEW: 변경 범위 diff·보안·최종 source/app/DMG identity는 GUI 재개 시 재검증.

## 결과
- 변경: document-create substage, focus 상태 대기, probe timeout의 direct child 강제 종료와 output-limit 분류.
- 테스트: packaged UI TS 36, probe TS 13, native report 29 PASS. 이전 fresh build는 잠긴 세션의 focus failure/timeout을 기록했으나 최신 source의 최종 GUI 결과는 없음.
- 문서: source indexes·MVP_RELEASE·plan 반영.
- 위험/다음: 사용자가 암호 공유 없이 로컬 화면 잠금을 해제한 뒤 task012를 재개한다. 그 전에는 독립적인 Phase 4 headless geometry와 Phase 5A만 진행한다.
