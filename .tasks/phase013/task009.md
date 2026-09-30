# 작업 009: 실제 Mach-O arm64와 승인 icon 검증
Status: Completed

## 목표와 범위
- [x] Phase 3/F3: executable의 Mach-O 64 arm64 형식과 load-command 범위를 검사하고 target 이름만 맞는 파일을 거부한다.
- [x] 승인된 `.icns` 입력의 구조와 bundle 복사본의 byte identity를 검증한다.
- 제외: notice payload 대조, source 재계산, DMG mount/probe, OS 설치.

## 방법 선택
- 현재 순간: runner에 구조·byte identity 검사 추가; 마지막 app binary/header와 icon input/bundle bytes를 읽기 전용으로 대조했다. 새 package 인증은 아님.
- 대상 언어·실행 단위: Node tooling, 임시 binary fixtures.
- 지배적 위험: 테스트용 임의 텍스트도 package 통과하거나 아이콘 설정 이름만 같은 다른 이미지가 승인됨.
- 선택한 방법론·패턴: wrong arch/non-Mach-O/invalid icns/mismatch RED → header·chunk·digest 검사 → 기존 runner 회귀.
- 검증 근거·종료 기준: 실패 code가 안정적이고 유효 fixture·실제 macOS bundle 입력이 통과한다.

## 검증
- [x] RED: plain-text/wrong-arch binary 및 malformed/different icon 4개 실패 재현.
- [x] GREEN: bounded Mach-O load commands/arm64/execute type, ICNS PNG chunk와 approved input bytes; runner 21/21 PASS.
- [x] REFACTOR: Not required: runner 검사 단계의 작은 독립 helper.
- [x] DOCS: scripts/test indexes·MVP_RELEASE 동기화.
- [x] REVIEW: 실제 binary header가 Mach-O/arm64/36 command·icon 11 chunk/동일 입력인지 읽기 전용 확인; error·공백 검사 PASS.

## 결과
- 변경: fake/wrong-arch executable과 malformed/substituted icon에 안정적 오류.
- 테스트: focused runner 21/21 PASS; 기존 artifact header/icon read-only 조사. Fresh build는 후속.
- 문서: scripts/test source.md, MVP_RELEASE.
- 위험/다음: notice payload 대조와 no-rebuild probe 별도.
