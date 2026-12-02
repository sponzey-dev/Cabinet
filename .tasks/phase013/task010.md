# 작업 010: bundle notice 전체 payload 대조
Status: Completed

## 목표와 범위
- [x] Phase 3/F3: release bundle notice를 생성 입력 resource와 byte-for-byte 대조해 header만 맞는 위조·stale payload를 거부한다.
- 제외: notice collector 재구현, upstream 법률 판단, DMG mount, no-rebuild probe.

## 방법 선택
- 현재 순간: runner는 생성 resource를 빌드 입력으로 먼저 읽고 번들 notice bytes와 대조한다.
- 대상 언어·실행 단위: Node release tooling, temporary bundle fixture.
- 지배적 위험: 이름·header가 같은 과거/임의 notice를 새 app의 증거로 기록함.
- 선택한 방법론·패턴: header 유지 body mismatch RED → generated input digest 대조 → runner 회귀.
- 검증 근거·종료 기준: 같은 bytes 통과, body mismatch 거부, input 부재/손상 거부.

## 검증
- [x] RED: 동일 header 다른 payload·missing/invalid generated input 3개 실패 재현.
- [x] GREEN: 입력 payload validation·bundle bytes 대조, runner 24/24 PASS.
- [x] REFACTOR: Not required: 단일 input guard와 compare.
- [x] DOCS: scripts/test indexes·MVP_RELEASE 동기화.
- [x] REVIEW: generated input이 source fingerprint에 포함, path/본문 미로그·receipt 이전 오류·공백 검사 PASS.

## 결과
- 변경: header만 맞는 notice와 입력 부재/손상 거부.
- 테스트: focused runner 24/24 PASS.
- 문서: scripts/test source.md, MVP_RELEASE.
- 위험/다음: no-rebuild package probe와 fresh build.
