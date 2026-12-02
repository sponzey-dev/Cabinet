# 작업 001: 관리 문서 분류와 소유 역할 고정
Status: Completed

## 목표와 범위
- [x] Phase 1: 전체 사람이 관리하는 문서 inventory와 분류를 누락 없이 확정한다.
- [x] PROJECT의 계약 소유 역할과 README의 문서 진입 링크를 연결한다.
- 제외: 제품 동작, 법적 조건, archive 재작성, 사용자 runtime 문서 내용 열람.

## 방법 선택
- 현재 순간: root 문서와 13개 source index가 존재하나 문서별 소유/상태 규칙이 분산됐다.
- 대상 언어·실행 단위: Markdown, repository 문서 inventory.
- 지배적 위험: 연구/과거 기록이나 로컬 앱 데이터를 현행 제품 계약으로 오인.
- 선택한 방법론·패턴: 비동작 문서 baseline → 소유 문서/참조 정리; 형식적인 문장 테스트 없음.
- 검증 근거·종료 기준: rg inventory와 아래 분류의 일치, 상대 링크 존재, targeted diff·공백 검사.

## Inventory

관리 문서 25개(root 12, source index 13). `.tasks/plan.md`와 task/state/context는 실행 제어 기록으로 별도 분류한다. 제외: `.git`, dependency/vendor, target/dist, `.sponzey-cabinet` 로컬 runtime data, generated notices. `.tasks/phase001`~`phase012`는 보존된 작업 이력이며 재작성하지 않는다.

| 경로 | 분류 |
| --- | --- |
| `AGENTS.md` | 강제 규칙 |
| `PROJECT.md` | 목표·요구 상태 |
| `README.md` | 진입 안내 |
| `MVP_RELEASE.md` | 운영·릴리스 검증 |
| `ROADMAP.md` | 단계별 산출물 |
| `SCHEDULE.md` | 의존 순서·범위 |
| `TECHNICAL_DECISIONS.md` | 기술 결정 |
| `NATIVE-DEPENDENCY-GATE.md` | native 결정 |
| `RESEARCH.md` | 역사적 제품 조사 |
| `MD-RESEARCH.md` | 역사적 편집기 조사 |
| `LICENSE` | 라이선스 원문 |
| `COMMERCIAL-LICENSE.md` | 별도 허가 경계 |
| `apps/desktop/src/source.md` | UI source index |
| `apps/desktop/tests/source.md` | UI/test index |
| `apps/desktop/src-tauri/source.md` | package index |
| `apps/desktop/src-tauri/src/source.md` | runtime index |
| `contracts/openapi/source.md` | schema index |
| `crates/cabinet-domain/src/source.md` | domain index |
| `crates/cabinet-ports/src/source.md` | port index |
| `crates/cabinet-usecases/src/source.md` | usecase index |
| `crates/cabinet-core/src/source.md` | core index |
| `crates/cabinet-adapters/src/source.md` | adapter index |
| `crates/cabinet-platform/src/source.md` | platform index |
| `crates/cabinet-server/src/source.md` | transport index |
| `scripts/source.md` | build/tool index |

## 검증
- [x] BASELINE: recursive 문서 경로 탐색에서 root/소스 인덱스 외 로컬 runtime body.md 6개를 확인하고 내용은 읽지 않았다.
- [x] GREEN: inventory 25/25 일치; README/PROJECT 상대 링크 37개 존재 확인.
- [x] REFACTOR: Not required: production 구조 변경 없음.
- [x] DOCS: PROJECT 문서 소유 규칙, README 전체 문서 진입점.
- [x] REVIEW: task 시작 baseline 대비 diff·정책/라이선스 보존·공백 검사 통과.

## 결과
- 변경: root 12/source index 13 분류; runtime 데이터와 역사 기록은 보존.
- 테스트: read-only Node inventory/link 검사 PASS; `git diff --check -- README.md PROJECT.md .tasks` PASS. 동작 테스트는 문서 전용 변경이라 실행하지 않음.
- 문서: PROJECT 문서 역할과 README 링크 동기화. 소스 책임 변경 없어 source.md 편집 불필요.
- 위험/다음: 제품 요구별 구현/검증 근거는 다음 task에서 연결한다.
