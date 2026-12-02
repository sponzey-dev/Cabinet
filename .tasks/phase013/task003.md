# 작업 003: 현재 출시 상태와 실행 안내 통일
Status: Completed

## 목표와 범위
- [x] Phase 2: README/ROADMAP/SCHEDULE/MVP_RELEASE가 현재 계획·최신/역사 검증·설치 대기를 같은 의미로 설명한다.
- [x] 존재하는 build/test/probe 명령과 한계를 정확히 안내하고 오래된 실행 제약을 현재 사실로 쓰지 않는다.
- 제외: 아직 없는 no-rebuild 경로를 구현된 명령으로 문서화, 신규 기능, archive 변경.

## 방법 선택
- 현재 순간: PROJECT 상태표는 정리됐지만 나머지 문서는 REST-only closeout·과거 수치를 current로 기술한다.
- 대상 언어·실행 단위: Markdown·기존 script/manifest/CLI read-only 확인.
- 지배적 위험: 서로 다른 source/app의 증거를 합치거나 설치 미실행을 certified로 오인.
- 선택한 방법론·패턴: 소유 문서 MVP_RELEASE에 evidence 상태 집중, 요약 문서는 참조 연결.
- 검증 근거·종료 기준: 명령 경로·실제 옵션·링크·현재 표현·archive 근거와 targeted diff 대조.

## 검증
- [x] BASELINE: root 문서와 script·binary flags·Cargo test target 대조; 기존 수치와 archive 근거 분리.
- [x] GREEN: 기준 문서 5개·상대 링크 50개·command target 15개 검사 PASS. 진단 regex의 숫자 누락을 고쳐 재검사했으며 제품 결함으로 분류하지 않음.
- [x] REFACTOR: Not required: 문서 변경만 수행.
- [x] DOCS: 네 기준 문서·PROJECT 참조의 상태 통일; MVP_RELEASE가 최신/역사 evidence를 소유.
- [x] REVIEW: 미구현 no-rebuild·유예·환경 대기 보존, baseline diff·공백 검사 통과.

## 결과
- 변경: REST-only/current 인증 과장 제거, release/serial/ignored 명령, 현행 wrapper rebuild 경계와 기록된 source/DMG 상태 명시.
- 테스트: read-only 문서/명령 검사 PASS; `git diff --check -- README.md PROJECT.md ROADMAP.md SCHEDULE.md MVP_RELEASE.md .tasks` PASS. 제품/빌드는 실행하지 않음.
- 문서: README/ROADMAP/SCHEDULE/MVP_RELEASE 갱신. 과거 수치/계획은 historical로 유지.
- 위험/다음: 연구/ADR/native 결정과 source indexes의 역사/계약 검토는 별도 task.
