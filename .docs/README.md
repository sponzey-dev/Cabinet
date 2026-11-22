# 프로젝트 문서 지도

기준 문서 이관: 2026-11-02 / 개발 계획·보관 위치 연결 갱신: 2026-11-03. 목적: 현재 제품의 정의·기능·정책·설계·다음 계획의 기준 위치를 하나로 연결한다. 실행 결과는 [검증 기록](release/evidence.md), 결정은 [제품 방향 결정](decisions/product-direction.md)이 소유한다.

## 읽는 순서와 권위

1. [루트 README](../README.md): 개인용 로컬 지식 관리 앱의 소개·목표·현재 범위·기술·라이선스.
2. [제품 개요](product/overview.md) → [기능 지도](product/capabilities.md): 사용자 결과와 REQ-01~26의 명세·구현·검증 상태.
3. [시스템 구조](architecture/system.md) → 해당 도메인 계약과 정책: 모듈 책임·데이터 소유권·금지 경계.
4. [다음 계획](plans/plan.md) → [같은 Mac 실사용 인수](plans/macos-personal-readiness.md): 착수 조건·순서·관찰 가능한 완료 조건.
5. 구현할 때 [AGENTS.md](../AGENTS.md)의 개발 규칙과 해당 실행 task를 적용한다. AGENTS는 제품 상태표가 아니다.

| 책임 | 유일한 기준 문서 | 관련 문서 |
| --- | --- | --- |
| 사용자·목표·범위 | [제품 개요](product/overview.md) | 루트 README는 소개 요약 |
| 요구 ID·진척 판정 | [기능 지도](product/capabilities.md) | 상세 계약·증거에 연결 |
| 데이터 보존·삭제·복원 D1 | [데이터 수명주기 정책](policies/data-lifecycle.md) | Document/Assets 계약은 이 정책을 참조 |
| 문서 편집·현재/이력·diff·복원 계약 | [문서 계약](domains/documents/contract.md) | REQ-02~08 |
| 첨부 등록·연결·해제·원본 삭제 계약 | [첨부 계약](domains/assets/contract.md) | REQ-04 |
| 모듈·데이터 경계·리소스 운영 | [시스템 구조](architecture/system.md) | 실제 코드 위치 |
| 품질 수치·측정 조건 | [품질 목표](architecture/quality-targets.md) | 검증 결과는 evidence |
| 우선순위·DOC-09·범위 결정 | [제품 방향 결정](decisions/product-direction.md) | 사용자 명시 답변 |
| parser·Graph·shell·editor 기술 선택 | [기술 결정](decisions/technical-decisions.md) | 원문 결정은 보관본 |
| 다음 단계·진행 조건 | [프로젝트 계획](plans/plan.md) | 수동 인수의 상세 사례 별도 |
| 개발 실행 단계·검증·DoD | [개발 계획](../.tasks/plan.md) | 프로젝트 계획 READY-01~05와 연결 |
| 과거 검증 결과·artifact 한계 | [검증 기록](release/evidence.md) | task/receipt 원본 보존 |

기능의 존재, 명세 확정, 구현 완료, 자동 검증, 사람의 실사용 확인, 공개 출시를 서로 바꿔 쓰지 않는다. 현재 실사용 계획은 CASE-MAC-001 PASS, CASE-MAC-002~004 PARTIAL, 이후 본 인수 NOT RUN이다. [현재 검증 기록](release/evidence.md#현재-인수--ready-02-진행-중)과 연결된 실행 문서에서 source/fixture·자동/실제 UI/사람 결과를 구분한다.

## 기존 문서 이관

루트의 아래 다섯 문서는 링크 안내만 남긴다. 같은 정책의 두 기준본을 유지하지 않는다.

| 이전 위치 | 새 기준 | 이관 전 전체 원문 |
| --- | --- | --- |
| PROJECT.md | 제품 개요·기능 지도·도메인 계약·데이터 정책 | [PROJECT 보관본](archive/2026-11-02/PROJECT.md) |
| ROADMAP.md | 프로젝트 계획·제품 방향 결정·제품 개요의 장기 방향 | [ROADMAP 보관본](archive/2026-11-02/ROADMAP.md) |
| SCHEDULE.md | 프로젝트 계획의 의존 순서·착수/종료 조건 | [SCHEDULE 보관본](archive/2026-11-02/SCHEDULE.md) |
| MVP_RELEASE.md | 검증 기록·실사용 인수 계획 | [MVP_RELEASE 보관본](archive/2026-11-02/MVP_RELEASE.md) |
| TECHNICAL_DECISIONS.md | 기술 결정·제품 방향 결정 | [기술 결정 보관본](archive/2026-11-02/TECHNICAL_DECISIONS.md) |

[보관 명세](archive/2026-11-02/README.md)는 원문 해시와 이관 방법을 기록한다. 보관본의 당시 미래 설계·미완료·활성 표현은 현재 착수 지시가 아니다. 후속 기능을 실제 계획에 올릴 때 기능 지도와 보관본의 세부 제안을 함께 조사하고 필요한 결정을 받는다.

실행·참고 자료의 위치와 역할은 다음과 같다.

- [개발 실행 계획](../.tasks/plan.md): 현재 실사용 준비의 범위·단계·검증·완료 조건. READY-01을 마치고 READY-02 실행 중이며 실제 상태는 task-list/진행 문서가 소유한다.
- [phase030](../.tasks/phase030/README.md): 완료된 첨부 A1~A4의 plan/state/task001~077·receipt·로그 117개를 2026-11-03 사용자 선택으로 이동했다. 기존 phase001~029는 유지한다. 원문과 새 실행 결과를 구분한다.
- [OpenAPI 계약](../contracts/openapi/source.md): 기존 선택적 REST의 machine-readable 계약 안내. 스키마는 이동하지 않았다.
- 각 소스 디렉터리의 source.md: 구현 파일 색인. 제품 정책을 새로 소유하지 않는다.
- [RESEARCH](../RESEARCH.md), [Markdown 연구](../MD-RESEARCH.md): 당시 조사 자료. 최신 시장·가격 사실 또는 현행 요구의 증거로 승격하지 않는다.
- [Native dependency gate](../NATIVE-DEPENDENCY-GATE.md): 특정 과거 의존/권한 검토와 승인 증거.
- [LICENSE](../LICENSE), [상용 라이선스 정책](../COMMERCIAL-LICENSE.md): 원문 유지. 기획 문서는 별도 사용 허가나 판매 조건을 부여하지 않는다.
