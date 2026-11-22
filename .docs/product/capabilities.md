# 기능 지도와 개발 상태

목적: 기존 REQ-01~26 ID를 유지하면서 명세·구현·검증·다음 우선순위를 분리한다. 정의 기준일: 2026-11-02 / 실행 상태 연결: 2026-11-04. 목표는 [제품 개요](overview.md), 실제 통과 범위는 [검증 기록](../release/evidence.md)을 따른다.

명세 상태의 “확정”은 현재 제한된 기능 계약을 뜻한다. 구현의 “경계 구현”은 그 기능 경계의 구현이며 장기 요구 전체 완료가 아니다. 표의 과거 검증은 당시 source에 귀속한다. 현재 계획은 READY-01/CASE-MAC-001 PASS, READY-02/CASE-MAC-002~004 PARTIAL이며 나머지 본 인수는 NOT RUN이다. 세부 결과는 [현재 인수 기록](../release/evidence.md#현재-인수--ready-02-진행-중)을 따른다.

현재 REQ-02/12/26은 실제 기본 한글·focus·두 줄 표시·undo/redo·본문 저장/원문 취소 확인과 발견 결함 수정을 진행했다. REQ-03/04/09~11은 실제 route/current 관계·첨부 공유 보존·보관 Canvas 재열기·Graph 필터/태그 증거가 있다. 추천의 새 실제 입력·실패/미지원 안내·태그 원문 보존 수정의 artifact 인수는 남았다. 이 부분 결과를 요구 전체 완료나 최신 source의 최종 인증으로 승격하지 않는다.

우선순위: “이번”은 기존 기능의 인수·발견 결함 보완 대상으로, 새 기능 추가 승인이 아니다. “영향 회귀”는 기존 경계를 변경한 경우 검사한다. “후속”은 현 계획 밖이며 착수 전 정의/결정이 필요하다. 납기나 기능 전체 완료율은 산출하지 않는다.

| ID / 도메인·목적 | 명세 확정 상태·소유 문서 | 구현 상태 | 검증 상태·대표 근거 | 다음 우선순위·의존성 |
| --- | --- | --- | --- | --- |
| REQ-01 플랫폼·배포 | 현재 macOS 범위 확정 / [개요](overview.md) | 부분: arm64 unsigned app/DMG·자동 초기화 | task077 package 자동 PASS 기록. clean-machine·공개 RC 미실행 | 이번: CASE-MAC-001/007/010. 다른 컴퓨터 제외 |
| REQ-02 문서·위키 편집 | 현재 계약 확정 / [문서](../domains/documents/contract.md) | 경계 구현: Milkdown·source modal·canonical·fallback | 과거 authoring/restart·TS와 현재 부분 인수. 기본 한글 확인, 수정 앱 추천/광범위 Markdown 미완료 | 이번: CASE-MAC-002. REQ-03/07/14 |
| REQ-03 제목·공통 shell·재개 | 현재 계약 확정 / [문서](../domains/documents/contract.md), TD-003 | 경계 구현: 첫 줄 제목·root recent·Document 재개 | 과거 route/readback 자동 PASS. 사람 동선 미확인 | 이번: CASE-MAC-003/004. REQ-02/11 |
| REQ-04 첨부 lifecycle | D1·현재 계약 확정 / [첨부](../domains/assets/contract.md) | 경계 구현: 등록·기존 연결·해제·별도 원본 삭제·journal 재시도 | task045~054/076~077 PASS 기록, same-Mac 자동 범위 | 이번: CASE-MAC-003/006/008. Document/Canvas current 참조 필수 |
| REQ-05 버전 비교 | 현재 계약 확정 / [문서](../domains/documents/contract.md) | 경계 구현: current↔version·version↔version·첨부 차이 | 기능·Unicode·중간 삽입과 task058/065 성능 기록 | 이번: CASE-MAC-005. REQ-07 |
| REQ-06 복원 | 현재 계약 확정 / [문서](../domains/documents/contract.md) | 경계 구현: preview·guard·append·idempotency·부분 실패 복구 | 과거 no-write/conflict/restart 자동 PASS. 모든 장애 조합 인증 아님 | 이번: CASE-MAC-005/006/008. REQ-04/07/14 |
| REQ-07 투명한 이력 | current/history 계약 확정, Git은 DOC-09 / [문서](../domains/documents/contract.md) | 부분: 별도 조회·페이지·시각/요약·ID 비노출 | task057/065와 package 기록. 승인/원격 backup은 범위 밖 | 이번: CASE-MAC-005/007. file-backed 유지 |
| REQ-08 current 완전 삭제 | 현재 계약 확정 / [문서](../domains/documents/contract.md) | 경계 구현: expected guard·Inbox 정리·projection fan-out·재시도 | 과거 current/history/Graph/restart 계약 기록 | 이번: CASE-MAC-006/008. history/공유 원본 보존 |
| REQ-09 Graph 탐색 | 현재 조회·표현 계약 확정 / [탐색](../domains/exploration/contract.md), TD-002 | 부분: Global/Local·고아·태그·그룹·시간순·force | task062/067/077 등의 scoped 자동·규모 기록 | 이번: CASE-MAC-004/006/007. 조직/CRM/AI 후속 |
| REQ-10 Canvas | 현재 durable/표현 계약 확정 / [탐색](../domains/exploration/contract.md) | 부분: 문서/첨부/메모·배치·연결·viewport·보관 | task062/067/077·D1 archived Canvas 보존 기록 | 이번: CASE-MAC-003/004/007. 고급 embed/변환 후속 |
| REQ-11 검색·링크/백링크 | 현재 indexed 조회 계약 확정 / [탐색](../domains/exploration/contract.md) | 부분: FTS5·current·pagination·asset metadata·관계 | task059/060/064/066 및 package 기록 | 이번: CASE-MAC-004/006. semantic/AI/ranking 확장 후속 |
| REQ-12 Quick Capture·Inbox | 현재 흐름 확정 / [실사용 인수](../plans/macos-personal-readiness.md) | 경계 구현: canonical 저장·durable handoff·Inbox | task063·package와 실제 hotkey/기본 한글·숨김/재열기 부분 확인. 새 capture→Inbox 열기 미완료 | 이번: CASE-MAC-002/007. REQ-02/03/14 |
| REQ-13 backup/restore | 현재 로컬 범위 확정 / [데이터 정책](../policies/data-lifecycle.md) | 부분: current/history·assets·Canvas·readback | 과거 preservation/restart package PASS 기록 | 이번: CASE-MAC-006/007/008. cloud·새 형식 후속 |
| REQ-14 초기화·migration·복구·설정 | 현재 자동 초기화/보존 계약 확정 / [시스템](../architecture/system.md) | 부분: 자동 store·현재 migration/recovery 경계 | 기존 startup/runtime/package 기록. clean install 별도 | 이번: CASE-MAC-001/007/008. 위치 이전/AI 설정 후속 |
| REQ-15 고급 편집·template·snippet | 기본 편집 밖 세부 미확정 / [보관 PROJECT](../archive/2026-11-02/PROJECT.md) | 일부 기반. 장기 항목 전체 미구현 | 개별 코드 존재를 완성 증거로 취급하지 않음 | 후속. 기존 편집 결과가 선행 |
| REQ-16 고급 첨부·OCR·WebDAV·ZIP | 기본 lifecycle 밖 세부 미확정 / [보관 PROJECT](../archive/2026-11-02/PROJECT.md) | 일부 계약/후보. 제품 전체 미구현 | 현재 REQ-04 증거로 고급 기능 통과 주장 불가 | 후속. 형식·용량·보안·비용 먼저 결정 |
| REQ-17 owner/reviewer·승인 workflow | 미래 / [개요](overview.md) | 일부 공통 모델/계약, 현재 UI 제품 아님 | 실제 현재 제품 인증 없음 | deferred_future. 현재 개인 앱 gate 제외 |
| REQ-18 AI·provider·인용 | 미래 세부 미확정 / [개요](overview.md) | 일부 port/model, 실제 provider 제품 완료 아님 | 실제 AI 사용자 여정 인증 없음 | 후속. 자료 접근·전송·비용 결정 선행 |
| REQ-19 plugin·marketplace | 미래 세부 미확정 / [개요](overview.md) | 기반 후보, 실제 desktop lifecycle 미입증 | 현재 package 증거 없음 | 후속. 확장 보안·호환성 먼저 |
| REQ-20 import/export | 현재 원본 backup 경계만 확정 / [데이터 정책](../policies/data-lifecycle.md) | 부분: 광범위 wiki/vault/format 미완성 | REQ-13 scoped 기록만, 모든 형식 인증 없음 | 후속. lossless 계약·fixture 필요 |
| REQ-21 선택적 local REST | 기존 read/search 계약 확정 / [OpenAPI](../../contracts/openapi/source.md) | 경계 구현: opt-in loopback·bearer lifecycle | task064/077 synthetic PASS. production Keychain 별도 | 영향 회귀: CASE-MAC-009. 신규 API·원격·write 없음 |
| REQ-22 MCP·connector·CRM | 미래 / [개요](overview.md) | 일부 소스/계약, 현재 범위 제외 | deferred MCP는 미실행 분류 유지 | deferred_future. 이번 task/gate에 추가 금지 |
| REQ-23 로컬 권한·lock·redaction·audit | 기존 local guard만 확정 / [시스템](../architecture/system.md) | 부분: trusted context/REST guard. 완전한 lock UI 미입증 | synthetic 권한 경계 기록. 조직 UI 인증 아님 | 영향 회귀. 조직 정책/관리 UI 후속 |
| REQ-24 서버·협업·SSO·cloud | 미래 / [개요](overview.md) | 일부 계약. 배포된 공유 제품 아님 | production 인증 없음 | deferred_future. 현재 release gate 제외 |
| REQ-25 계층·설정·로그·검증 | 기존 규칙 확정 / [AGENTS](../../AGENTS.md)·[품질](../architecture/quality-targets.md) | 지속 적용. 전체 제품/host 무결점 보장 아님 | task069 Rust·task077 TS/자동·감사 기록 | 이번 전 단계의 변경 검증. CASE-MAC-008/010 |
| REQ-26 밀도·keyboard·narrow·오류 UX | 현재 사용성 기준 확정 / [실사용 인수](../plans/macos-personal-readiness.md) | 부분: scoped route/overflow/keyboard 자동 검증 | 과거 browser/WebView와 현재 좁은 창/keyboard actual. 기본 사람 입력 부분 확인, 추천/안내 전체 미완료 | 이번: CASE-MAC-002~010 |

이 표는 원래 요구를 삭제·재번호화하지 않는다. [보관본](../archive/2026-11-02/PROJECT.md#요구사항-상태표)의 더 넓은 기능 제안은 미래 후보이며 착수 전 상세화한다. 현재 기능 결과를 확인하다 발견한 결함만 이번 계획에 포함하고, 고급 기능 부재를 결함으로 바꾸지 않는다.
