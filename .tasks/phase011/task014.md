# 작업 014: P3 Status and Editor Decision Documentation
Status: Completed

## 목표와 범위
- [x] 기준 문서가 P3 REST/MCP plan active 상태와 아직 미구현인 listener/package evidence를 정확히 구분한다.
- [x] TD-004가 Milkdown-first single surface와 CodeMirror source modal의 현행 editor 계약을 supersede한다.
- 제외: REST/MCP 완료 선언, 제품 기능/코드 변경, signing/notarization 상태 변경

## 방법 선택
- 현재 순간: README/PROJECT/ROADMAP/MVP_RELEASE가 P2를 active로 표시하고 TD-004는 CodeMirror default editor를 Accepted로 남겨 현재 AGENTS/제품 계약과 충돌한다.
- 대상 언어·실행 단위: 제품/roadmap/technical decision Markdown documents
- 지배적 위험: 계획 상태를 구현 완료로 오표시하거나 canonical Markdown 저장 규칙을 약화하는 것
- 선택한 방법론·패턴: docs-only reconciliation, plan/evidence cross-check, superseded ADR status with successor decision
- 검증 근거·종료 기준: 모든 기준 문서가 P3 active/in-progress와 no listener/package completion을 일관되게 표현하고 TD-004 successor가 현행 editor boundary를 명시한다.

## 검증
- [x] RED: stale P2 status와 CodeMirror-first TD-004 wording 위치를 확인
- [x] GREEN: P3 active/in-progress와 no listener/package evidence status를 기준 문서에 동기화
- [x] REFACTOR: roadmap/MVP editor wording을 Milkdown-first contract로 정렬
- [x] DOCS: README, PROJECT, ROADMAP, MVP_RELEASE, SCHEDULE, TECHNICAL_DECISIONS 동기화
- [x] REVIEW: P3 completion·server/shared scope를 주장하지 않고 macOS personal-local 제외 범위를 보존함을 확인

## 결과
- 변경: P3 active status, no listener/package completion evidence, current editor decision documentation
- 테스트: targeted stale-status search와 `git diff --check` -> PASS
- 문서: README.md, PROJECT.md, ROADMAP.md, MVP_RELEASE.md, SCHEDULE.md, TECHNICAL_DECISIONS.md 완료
- 위험/다음: Phase 0 broad Cargo baseline command is waiting on an external Cargo lock; completion requires its result.
