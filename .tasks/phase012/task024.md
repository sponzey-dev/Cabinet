# 작업 024: 첨부 미리보기의 이미지·텍스트 넘침 수정

Status: Completed

## 목표와 범위

- [x] 큰 이미지가 미리보기 칸 안에 비율을 유지하고 파일 정보·버튼을 가리지 않는다.
- [x] 긴 텍스트는 미리보기 안에서 스크롤하며 파일 정보와 겹치지 않는다.
- 제외: 첨부 저장·연결·삭제 계약 변경, clean-machine 설치 승인.

## 방법 선택

- 현재 순간: 사용자 스크린샷과 실제 React inspector/browser fixture에서 이미지·텍스트 넘침을 재현했다.
- 대상: desktop presentation stylesheet와 기존 React surface 회귀 테스트.
- 위험: grid auto minimum이 이미지 고유 크기를 수용해 120px 프레임 밖으로 콘텐츠를 그리는 것.
- 방법: zero-minimum grid tracks, bounded image size와 contain, 내부 text scroll. 저장 로직 변경 없음.
- 종료 기준: 관련 회귀, 빌드된 CSS의 실제 browser geometry·hit testing, 새 앱/DMG 빌드.

## 검증

- [x] RED: image/text inspector의 bounded-grid 회귀 2개 실패. 수정 전 browser에서 세로·정사각 이미지와 긴 텍스트의 넘침을 재현했다.
- [x] GREEN: exploration surface 34/34, authoring/asset controller/library wiring 80/80 통과.
- [x] Browser: built CSS + 실제 React inspector에서 두 폭(275/600px) × 세로/가로/정사각/긴 텍스트 8개 모두 bounds·heading separation·button hit test·image loading·text scroll 통과.
- [x] REFACTOR: 불필요. 기존 CSS 규칙만 수정하고 비자명한 grid minimum 이유를 주석으로 기록했다.
- [x] DOCS: desktop source/test indexes 동기화. 이전 RC receipt는 새 빌드 이후 갱신한다.
- [x] REVIEW: fresh app/DMG, read-only DMG app identity와 `git diff --check` 통과. 기존 unrelated stylesheet 변경을 보존했다.

## 결과

- 변경: image min/max bounds, zero-minimum preview tracks와 clipping, text preview internal scrolling.
- 검증: `node scripts/build_desktop_assets.mjs` PASS; 관련 테스트 114/114; 실제 Chromium 렌더링 8/8.
- Bundle: `node scripts/build_unsigned_macos_release.mjs` PASS; source fingerprint `ec1ab9d31500b2e9d206b0d3bdce05a80c0ec54ece7d9c16e80a5db00b04e752`.
- 다음: task023 설치 대상을 새 receipt로 갱신했다. 이전 전체 회귀·REST 결과는 이전 빌드 근거이며 clean-machine 검증은 환경 부재로 미완료다.
