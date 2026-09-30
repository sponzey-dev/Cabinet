# 작업 011: 검증된 app의 no-rebuild package probe
Status: Completed

## 목표와 범위
- [x] Phase 3: 기존 fresh-build wrapper와 별개로 explicit receipt·app을 입력받아 빌드 없이 packaged smoke를 실행한다.
- [x] source/app/DMG fingerprint mismatch·marker 누락·restart profile 미초기화·bounded native 오류를 실패 처리한다.
- 제외: 실제 clean-machine GUI 승인, release 문서 최종 인증, 설치 OS 변경.

## 방법 선택
- 현재 순간: 별도 no-rebuild probe와 receipt-bound source/app/DMG 검사는 구현됐고 같은 artifact의 UI initial→restart→REST CLI가 한 번 통과했다. 초기 UI CLI는 그 전에 두 번 실패했으나 native 원인 코드가 보존되지 않았다.
- 대상 언어·실행 단위: Node tooling + packaged Rust binary process boundary, synthetic receipt fixtures.
- 지배적 위험: 단발 성공으로 초기 실패를 숨기거나 민감한 process stdout을 오류 로그에 남김.
- 선택한 방법론·패턴: 기존 stale receipt·missing marker·uninitialized restart RED/GREEN을 유지하고 native error-code RED → bounded 진단 → 동일 artifact 재검증. fresh-build entry는 유지한다.
- 검증 근거·종료 기준: no-build fixture, exact source/app/DMG 전후 digest, explicit profile 단계, timeout/final exit/native error code, 민감 stdout 비노출과 초기 실패 원인 분류.

## 검증
- [x] RED: stale/mismatched artifact·실패 marker·profile 오류·native failure diagnostics.
- [x] GREEN: no-rebuild probe and focused tests 57/57; `482fe4d…` artifact initial/restart/REST 두 차례 통과. 최신 `12655a5…` artifact의 문서 생성 실패는 안전하게 거부했다.
- [x] REFACTOR: Not required; process boundary와 receipt validator가 이미 분리되어 있다.
- [x] DOCS: scripts/test source.md, README 명령, MVP_RELEASE artifact별 결과·미확정 실패 동기화.
- [x] REVIEW: 임시 profile cleanup·bounded code/exit만 노출·원문 비로그, explicit executable/receipt identity, syntax/whitespace PASS.

## 결과
- 변경: no-rebuild receipt-bound probe, native code/exit/timeout 진단, private synthetic UI/REST profiles.
- 테스트: 집중 notice/runner/probe 57 PASS, 두 fresh build·DMG identity PASS; 최신 probe initial exit 1 `PHASE012_PACKAGED_UI_DOCUMENT_CREATE_FAILED`.
- 문서: scripts/test indexes·MVP_RELEASE 동기화; app UI smoke 자체의 원인 수정은 task012.
- 위험/다음: 같은 app digest에서 통과·실패가 모두 관찰됐다. 문서 생성 substage를 분리해 원인을 수정하기 전 Phase 3/5B package gate를 통과로 표시하지 않는다.
