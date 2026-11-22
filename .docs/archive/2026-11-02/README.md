# 주요 문서 이관 원본

목적: 2026-11-02 .docs 구조 정리 직전의 원문과 provenance를 보존한다. 현재 기준은 [문서 지도](../../README.md)다. 원문을 새 정책·착수 명령으로 읽지 않는다.

원문 전체를 보존하되 각 파일 앞에 보관 안내를 추가하고 Markdown 상대 링크만 보관 위치에 맞췄다. fenced/inline 경로는 원래 프로젝트 루트 기준 표기다. 아래 SHA-256은 **안내/링크 변환 전 원문 bytes**의 값이므로 이 보관 파일 자체의 digest와 다르다.

2026-11-03 사용자 승인으로 실행 기록이 이동하면서 Markdown 링크의 .tasks 직계 기록 경로를 .tasks/phase030으로 추적 갱신했다. 아래 원문 해시와 비교할 때는 이 링크 경로 변환도 역으로 적용한다. 보관 본문의 정책·상태·수치는 수정하지 않았다.

| 원본 | 원문 SHA-256 | 현재 소유 문서 |
| --- | --- | --- |
| PROJECT.md | 08f57da24c5087103006398707772041d42ece241239c2b0fc1ad8cd037957ee | [제품/기능](../../product/capabilities.md)·정책·도메인 계약 |
| ROADMAP.md | 5dde4681bb72be5e1a3119c0f8d213739c9d70763420466b8de7bce8b2ae8470 | [다음 계획](../../plans/plan.md)·제품 방향 결정 |
| SCHEDULE.md | 3378fac16edfc12a1a106cc134246bde190ed3058bf7089d8b5befab6e0b05c1 | [다음 계획](../../plans/plan.md) |
| MVP_RELEASE.md | 1c77af4427a2bb99f000fbaa0c41b69a6ba2a1d2960f8cf5fcf83f0154b21f86 | [검증 기록](../../release/evidence.md) |
| TECHNICAL_DECISIONS.md | 13c2f7fe3cd3f765bb51062b66961e9bdba26bc97b6bc25378f1c2c81614cf76 | [기술 결정](../../decisions/technical-decisions.md) |

기존 README의 사용자 확정 프로젝트 정의는 루트에서 계속 유지한다. .tasks·계약 스키마·코드·실행 산출물·앱 데이터는 이번 문서 이관 대상이 아니다.
