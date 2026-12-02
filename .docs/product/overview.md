# 제품 개요

목적: README의 프로젝트 정의를 사용자 결과·범위·성공 조건으로 상세화한다. 기능 상태는 [기능 지도](capabilities.md), 우선순위와 DOC-09는 [결정 기록](../decisions/product-direction.md)이 소유한다.

## 사용자와 해결할 문제

주 사용자는 개인 PC에서 문서·메모·첨부 자료를 축적하는 개인이다. 외부 서버·계정 운영 없이 자료를 소유하고, 흩어진 기록을 연결해 다시 찾으며, 변경이나 삭제가 가져올 영향을 이해해야 한다. 별도 조직 운영자·결재자·과금 관리자를 현재 역할로 만들지 않는다.

현재 제품은 macOS 개인용 로컬 데스크톱 앱이다. 기본 실행은 자동 초기화하며 외부 DB·검색 서버·Git CLI·Node.js·수동 환경 파일 편집을 요구하지 않는다. 개발 도구와 설치 앱의 runtime 의존은 구분한다.

## 목표와 사용자 여정

| 목표 ID | 사용자가 얻는 결과 | 요구사항 | 판단 방법 |
| --- | --- | --- | --- |
| GOAL-01 | 생각을 빠르게 남기고 같은 문서에서 이어 정리한다 | REQ-02/03/12/26 | capture→Inbox→편집→저장→재열기에서 본문·첫 줄 제목이 동일 |
| GOAL-02 | 필요한 현재 지식을 검색하고 관계로 다시 찾는다 | REQ-03/09/10/11 | 같은 문서로 이동, 삭제 문서 재노출 없음, 측정 조건별 조회 목표 |
| GOAL-03 | 문서·첨부의 변경 영향을 이해하고 되돌린다 | REQ-04~08/13 | diff·복원·참조 guard·실패 재시도·재시작 후 durable 결과 |
| GOAL-04 | 개인 Mac에서 수동 운영 없이 계속 쓴다 | REQ-01/12/14/25/26 | 자동 초기화, 창·종료·재시작, 오류 안내. clean-machine은 별도 범위 |
| GOAL-05 | 표현이 달라도 같은 원본과 계약을 사용한다 | REQ-02/09/10/21/25 | Markdown canonical, current catalog와 공통 usecase/port 유지 |

한 사용자 여정: 빠른 메모 → Inbox → 문서 편집·첨부 → 링크·Graph·Canvas → 검색 → 이력 비교·복원 → 백업·재시작 후 재사용. 다음 계획은 이 여정의 기존 기능을 같은 Mac에서 사람의 입력과 실제 저장 결과로 확인한다. [인수 사례](../plans/macos-personal-readiness.md)는 목표별 추적을 제공한다.

## 범위

| 구분 | 상태 | 경계 |
| --- | --- | --- |
| macOS 단일 사용자·로컬 workspace | 현재 | 구현·기록된 검증의 기준. 기존 기능의 실사용 준비가 다음 우선순위 |
| arm64 unsigned app/DMG | 기존 artifact 경계 | 설치 가능한 형식과 공개 배포 인증은 별개 |
| 기존 opt-in loopback REST read/search | 현재 기능의 영향 회귀만 | 기본 비활성, 기존 계약 유지. 신규 endpoint·write·원격 listener 추가 없음 |
| Windows/Linux native·Web/iOS/Android | deferred_future | 공통 core는 유지하되 구현·native 인증 gate로 추가하지 않음 |
| 개인 AI·plugin·connector·고급 import/export | 후속 후보 | 기능 지도와 보관된 연구에 남김. 착수 시 명세·비용·권한 결정 필요 |
| 공유 지식·MCP·self-host·SaaS·협업·조직/RBAC·SSO/SCIM·과금/관리 | deferred_future | 별도 명시 요구 전 현재 UI·task·출시 gate에 포함하지 않음 |
| clean-machine·다른 컴퓨터·production Keychain·서명/notarization·공개 RC | 이번 계획 제외 | 기존 미실행 상태 보존. 필요 시 별도 범위·artifact로 승인/검증 |

내부 Git 전환은 현재 단계에서 하지 않는다. file-backed 버전 저장소를 유지한다(DOC-09). 장기 Git 방향은 호환성·migration을 포함한 별도 후속 결정이다.

## 성공과 진척의 의미

2026-10-13 첨부 수명주기 A1~A4는 승인된 같은 Mac 자동 검증 범위에서 완료됐다. 전체 목표·실제 사용자 입력·모든 Markdown 조합·모든 장애·공개 출시 완료를 뜻하지 않는다. [검증 기록](../release/evidence.md)을 넘어서는 완료율을 만들지 않는다.

다음 단계의 성공은 [프로젝트 계획](../plans/plan.md)의 필수 사례가 같은 기준 artifact에서 PASS하고, 실패 시 원본을 보존하며 사용자에게 올바른 행동을 안내하는 것이다. 계획 문서 작성만으로 이 성공을 표시하지 않는다.

[품질 목표](../architecture/quality-targets.md)의 기존 조건별 예산을 유지한다. 현재 납기·인력·예산 한도·운영 SLA/RPO/RTO는 별도로 합의되지 않았다. 이 문서로 일정 약속·유료 서비스 구매·서버 운영을 만들지 않으며, 필요해지는 시점에 결정한다.
