# 작업 019: MCP 현재 제외와 장기 목표 문서 정합화
Status: Completed

## 목표와 범위
- [x] `PROJECT.md`의 제품 방향·REQ-22가 장기 MCP 목표, 기존 source/test 존재, 현재 release 제외·미인증을 구분한다.
- [x] `SCHEDULE.md`의 P0/P4+ API·MCP 계약이 현행 user scope에서 자동 활성화되지 않음을 명시한다.
- [x] README/ROADMAP/MVP_RELEASE의 현재 범위 문구를 재확인하고 기존 제외·유예 문구가 정합함을 확인한다.
- 제외: MCP 기능/API/code/test 변경·전용 acceptance 실행, Git-engine 결정, RC 기능 확장.

## 방법 선택
- 현재 순간: task018은 Completed이며 fresh receipt와 정적 package 검사 통과; inspect 결과 task019가 다음 작업이다. MCP 관련 server/adapter source와 tests는 worktree에 존재하고 PROJECT REQ-22, README, MVP_RELEASE, ROADMAP은 현재 제외/유예를 표기한다. PROJECT의 일부 제품 목표 및 SCHEDULE 단계 설명은 MCP를 기본/핵심 목표처럼 읽힐 수 있다.
- 대상 언어·실행 단위: 문서 전용; `PROJECT.md`, `SCHEDULE.md` 우선. 다른 범위 문서는 검증 후 필요한 경우에만 수정.
- 지배적 위험: 장기 목표를 삭제하거나 현재 제품·release scope로 오인하는 것; MCP 코드 부재 또는 인증을 과장하는 것.
- 선택한 방법론·패턴: 증거 기반 작은 문서 정합화. 기능 변경이 아니므로 RED test 불필요; 변경 전/후 문서 기준과 link/line/whitespace 검증.
- 검증 근거·종료 기준: DOC-16 근거 위치와 user/AGENTS priority를 유지하고, 현재/장기/미인증 상태가 주요 문서에서 일치. release source roots 검토 후 task018 receipt 재사용 가능 여부 판정.

## 검증
- [x] BASELINE: active plan DOC-16, AGENTS MCP approval boundary, PROJECT REQ-22 and target statements, SCHEDULE, README, MVP_RELEASE, ROADMAP inspected; task018 is Completed.
- [x] GREEN: PROJECT and SCHEDULE scope wording corrected; no MCP feature work performed.
- [x] REFACTOR: Not required — documentation-only status clarification.
- [x] DOCS: PROJECT/SCHEDULE updated; README/ROADMAP/MVP_RELEASE verified as already aligned or updated if evidence requires.
- [x] REVIEW: targeted diff, citation/heading locations, links, whitespace, changed-file scope, and receipt fingerprint boundary verified.

## 결과
- 변경: `PROJECT.md` long-term product framing 및 REQ-22 status/evidence를 갱신했다; `SCHEDULE.md`의 장기·과거 MCP 계획과 현재 제외 범위를 분리했다. README/ROADMAP/MVP_RELEASE의 현재 제외·유예 표현은 유지했다.
- 테스트: Not run — 문서 전용. `git diff --check -- PROJECT.md SCHEDULE.md` passed; receipt source inputs are limited to `apps/desktop`, `crates`, `packages`, `scripts` and root manifests, so root-doc edits do not change source fingerprint.
- 문서: PROJECT/SCHEDULE completed; README/ROADMAP/MVP_RELEASE checked and already aligned. No source indexes or code comments changed.
- 위험/다음: MCP source/tests remain in worktree but are not release certification; do not add feature work or a dedicated gate. Proceed to same-receipt GUI subgate only after plan/state/context hashes are refreshed and a usable GUI session is verified.
