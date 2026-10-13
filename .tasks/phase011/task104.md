# 작업 104: REST-only Release Documentation Closeout

Status: Completed

## 목표와 범위

- [x] README, PROJECT, ROADMAP, MVP_RELEASE, SCHEDULE의 현재 구현/검증 상태를 macOS personal-local REST read/search 완료 증거와 일치시킨다.
- [x] MCP, remote/shared, write API, 타 플랫폼을 명시적으로 deferred로 유지한다.
- 제외: 제품 기능 추가, server deployment, 외부 integration, signing/notarization.

## 방법 선택

- 현재 순간: REST lifecycle, actual HTTP, 10k p95, unsigned package smoke는 증거가 있으나 기준 문서에는 이전 구현 중/MCP 범위 문구가 남아 있다.
- 지배적 위험: historical archive를 current release claim으로 오인하거나 MCP를 현재 범위에 포함시키는 일.
- 종료 기준: 기준 문서들이 동일한 REST-only completion/deferred matrix와 safe verification commands를 가리킨다.

## 검증

- [x] RED: stale P3 implementation-in-progress and bundled-MCP wording identified in all five documents.
- [x] GREEN: all five authoritative documents state the same personal-local REST-only scope and evidence.
- [x] DOCS: source/task/state links remain accurate.
- [x] REVIEW: no unverified deployment, remote, MCP, write, signing or platform claim.

## 결과

- 변경: README, PROJECT, ROADMAP, MVP_RELEASE and SCHEDULE now distinguish completed desktop-owned loopback REST v2 read/search from deferred MCP, remote/shared, write and platform work; MVP release commands include the 10k gate and unsigned package smoke.
- 테스트: targeted stale-claim/deferred-scope search -> PASS; `git diff --check` for the five documents and task metadata -> PASS.
- 문서: five authoritative documents synchronized; source index remains current from task103.
- 위험/다음: Run the final locked/offline Rust, desktop TypeScript and package gates before declaring the plan achieved.
