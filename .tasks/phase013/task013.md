# 작업 013: 첨부 inspector 실제 Chromium geometry·hit 회귀
Status: Completed

## 목표와 범위
- [x] Phase 4/F4: 실제 decode 가능한 세로·가로·정사각 이미지와 긴 텍스트를 275/600px inspector에서 렌더링해 bounds·비율·heading separation·버튼 hit·내부 scroll을 판정한다.
- [x] 저장소에서 반복 실행 가능한 headless browser fixture/entry를 제공하고 renderer 부재를 skip 성공으로 처리하지 않는다.
- 제외: 첨부 저장 유스케이스, 전체 UI 재설계, 잠긴 macOS packaged WebView 승인.

## 방법 선택
- 현재 순간: built CSS와 실제 React inspector의 headless 8-case가 저장소 test에서 통과했다. packaged WebView는 잠금 해제 뒤 별도 판정이다.
- 대상 언어·실행 단위: desktop React presentation, built CSS, Node test/tooling과 headless Chromium.
- 지배적 위험: CSS 문자열이나 mock DOM만 확인해 실제 intrinsic image overflow와 클릭 가림을 놓침.
- 선택한 방법론·패턴: 같은 React inspector의 synthetic data와 의도적 구형 overflow 대조군을 실제 browser에 띄워 결함 검출 → 최소 fixture/geometry 검사 → 8개 경우 반복 검증.
- 검증 근거·종료 기준: decode/load·bounding rect·elementFromPoint·scroll 수치와 275/600px × 4종 PASS, 재현 entry·source index·정적 회귀 유지.

## 검증
- [x] RED: 의도적으로 intrinsic containment를 제거한 세로 이미지·긴 텍스트 대조군이 같은 browser 판정에서 실패.
- [x] GREEN: built CSS 생성 exit 0, headless 8-case와 기존 presentation 회귀 35 PASS.
- [x] REFACTOR: Not required; production UI/CSS 동작은 보존하고 테스트 fixture만 추가.
- [x] DOCS: test source.md, README 개발 조건, PROJECT REQ-04/26, MVP_RELEASE의 headless/packaged 구분 동기화.
- [x] REVIEW: loopback synthetic fixture·격리 임시 profile 정리, renderer 부재 fail closed, 대상 whitespace/marker 검사 통과.

## 결과
- 변경: 실제 React inspector + built CSS를 275/600px × 4종에서 측정하는 반복 실행 test.
- 테스트: `node scripts/build_desktop_assets.mjs` exit 0; geometry+presentation TS 35 PASS.
- 문서: source.md·README·PROJECT·MVP_RELEASE 갱신.
- 위험/다음: 실제 packaged WebView는 아직 미검증. Phase 5A 복원 실패 계약을 진행한다.
