# 작업 008: release build 전후 source 변동 거부
Status: Completed

## 목표와 범위
- [x] Phase 3/F3: 생성 입력 준비 뒤 시작한 source fingerprint와 build 종료 뒤 같은 input set을 비교해 변동된 빌드의 receipt를 거부한다.
- 제외: Mach-O/icon 검사, DMG identity, no-rebuild probe, 법적 조건.

## 방법 선택
- 현재 순간: runner가 build 뒤 source 내용을 재수집하고 차이가 있으면 receipt 발급 전에 거부한다.
- 대상 언어·실행 단위: Node release tooling·isolated Tauri executor fixture.
- 지배적 위험: 실행 중 바뀐 source를 이전 fingerprint로 인증하거나 generated output 변경을 오탐.
- 선택한 방법론·패턴: drift 재현 RED → build 이후 bounded 재계산과 stable error → 기존 receipt/DMG 회귀.
- 검증 근거·종료 기준: 소스 내용·파일 목록 drift 거부, generated dir 변경 허용, 유효 build receipt와 기존 runner tests 통과.

## 검증
- [x] RED: build 중 source 내용 변경·새 파일 추가 2개 test 실패 재현.
- [x] GREEN: post-build fingerprint 대조·stable error; runner 17/17 통과.
- [x] REFACTOR: Not required: 기존 runner 단계에 단일 guard.
- [x] DOCS: scripts/test indexes·MVP_RELEASE 반영.
- [x] REVIEW: generated target/dist 제외, source/notice 입력 포함, receipt 이전 오류·공백 검사 PASS.

## 결과
- 변경: build 후 source digest/file count 재계산·불일치 거부.
- 테스트: runner 17/17 PASS; 실제 source 변경 2가지 RED→GREEN.
- 문서: scripts/test source.md, MVP_RELEASE.
- 위험/다음: binary architecture/icon·notice payload 검사와 no-rebuild probe는 후속 task.
