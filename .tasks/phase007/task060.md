# 작업 060: macOS packaged memory measurement port
Status: Complete

## 목표와 범위
- [x] `ScaleEvidence` stage에서만 현재 process resident bytes를 반환한다.
- [x] macOS native memory 조회를 infrastructure 경계에 격리한다.
- [x] 정상 앱/다른 smoke stage와 unsupported platform은 fail-closed 처리한다.
- 제외: profile operation 측정과 report 조립.

## 검증
- [x] RED: stage guard, 양의 정수 응답, 실패 코드 테스트를 먼저 작성한다.
- [x] GREEN: native resident-memory provider와 Tauri command를 최소 구현한다.
- [x] REFACTOR: OS API와 command validation을 분리하고 mock provider로 테스트한다.
- [x] DOCS: smoke 전용 내부 포트이므로 주요 문서 동기화는 불필요하다.
- [x] REVIEW: 환경 변수/전역 mutable state/민감 정보 접근이 없는지 확인한다.

## 결과
- 변경: macOS Mach task resident-memory adapter와 guarded Tauri read command를 추가했다.
- 테스트: packaged contract 29/29, desktop binary 7/7(실제 resident bytes 포함).
- 문서: Not required
- 위험/다음: frontend measurement heap port를 비동기 native invoke에 맞춰야 한다.
