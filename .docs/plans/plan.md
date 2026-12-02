# 프로젝트 계획 — 기존 macOS 앱의 실사용 준비

작성일: 2026-11-02 / 실행 상태 연결: 2026-11-30. 상태: **READY-01~05 완료**. 같은 Mac 실사용 준비의 검증 범위는 [최종 감사](../../.tasks/task0021-0001.md)에 기록한다. [DEC-PRIORITY-01/DOC-09](../decisions/product-direction.md), [기능 지도](../product/capabilities.md), [인수 상세](macos-personal-readiness.md)를 따른다.

개발 실행 기준: [.tasks/plan.md](../../.tasks/plan.md) — 2026-11-03 작성. 실제 결과는 [검증 기록](../release/evidence.md)·[상세 태스크](../../.tasks/task-list.md)에 연결하며 READY-02 미완료 상태에서 READY-03~05를 시작하지 않는다.

## 고정할 목표와 범위

기존 개인용 macOS 앱에서 **기록→편집·첨부→탐색→비교·복원→백업·재시작**의 한 여정이 사람의 입력과 실제 저장 결과에서 일치하도록 한다. 새 대형 기능을 늘리지 않고, 확인된 현재 기능의 결함과 사용 안내 부족을 보완한다. 기반 저장소는 file-backed LocalVersionStore를 유지한다. 성능·데이터 보존 계약을 낮춰 통과시키지 않는다.

이전 [첨부 A1~A4 실행 계획](../../.tasks/phase030/plan.md)은 2026-10-13 완료 기록이다. 다음 계획이 미실행이라는 이유로 그 완료를 취소하거나, 완료된 checkbox를 새 검증으로 재사용하지 않는다. 2026-11-02 기획 정리에서는 .tasks를 이동하지 않았다. 2026-11-03 사용자가 보관 후 새 계획을 선택해 완료 기록 117개를 phase030으로 이동하고 별도 개발 실행 계획을 작성했다. 기존 phase001~029와 보관 원문을 보존한다.

이번 계획 밖: 다른 컴퓨터/clean-machine, production Keychain 실제 계정, 서명/notarization·공개 배포/RC, Git migration, 신규 REST/write/remote listener, MCP·AI·협업·타 플랫폼. 실제 개인 데이터나 macOS 보안 설정을 테스트용으로 변경하는 것도 포함하지 않는다.

## 의존 순서와 gate

| 단계 | 선행·착수 조건 | 작업 범위·산출물 | 실제 검증·완료 조건 |
| --- | --- | --- | --- |
| READY-01 기준선·격리 준비 | 현재 문서·결정 확인, 다음 개발 실행 요청이 있음 | 기존 source/app/DMG receipt 비교, host/도구/미완료 결함 목록, 기존 synthetic profile 소유권·정리 계획, CASE-MAC-001 결과 | artifact와 fixture를 식별하고 사용자 데이터 격리·관찰 가능한 readback 수단을 확보. 일치하지 않는 과거 receipt를 현재 PASS로 사용하지 않음 |
| READY-02 실제 기록·자료 정리 | READY-01 PASS·사람 입력 가능한 앱 session | CASE-MAC-002/003/004 실행. 입력/추천/focus/source modal·첨부/최근 문서·route 결함만 좁게 보완 | 한글 입력 원문·첫 줄 제목·첨부/공유참조·route 결과가 canonical readback과 일치. 실패 항목은 수정/재검증 전 미완료 |
| READY-03 변경·삭제·복구 | READY-02 PASS, READY-01 격리 fixture·기존 fault harness | CASE-MAC-005/006/008. diff/restore/current delete/asset delete·오류·같은 요청 재시도. 데이터 정책 준수 | no-write conflict, D1 차단, immutable history, 참조 보존, restart exact 결과. 실패를 성공/새 operation으로 우회하지 않음 |
| READY-04 종료·재시작·안내 | READY-03 PASS·복구된 정상 fixture | CASE-MAC-007/009와 CASE-MAC-010의 안내 검토. 창 숨김/명시 종료·shortcut lifecycle·backup/reopen·기존 REST 영향·안내 보완 | 동일 문서/참조/상태 재개, 중복 hook/process·허위 성공 없음. 알려진 제한과 사용자 행동이 실제 동작과 일치 |
| READY-05 동일 기준 최종 인수 | CASE-MAC-001~009와 010의 READY-04 안내 부분 PASS, 수정 source 고정 | 변경별 단위/통합·필요한 전체 회귀, 영향 성능, 같은 artifact package/restart·사람 인수, CASE-MAC-010의 시작 복구 안내·최종 증거/자원 감사·기능 지도 갱신 | source/app/DMG identity 체인, 명령 terminal·결과·readback·각 CASE 증거 확보. CASE-MAC-010을 포함한 필수 항목에 FAIL/NOT RUN이 없을 때만 “같은 Mac 실사용 준비 확인” |

검증은 단순히 단계 끝에서 한 번 실행하는 절차가 아니다. 결함을 고치면 먼저 재현 실패를 보존하고 TDD로 최소 수정한 뒤 해당 CASE와 영향 계약을 재확인한다. 정리가 필요하면 Tidy First로 동작 변경과 분리한다. 데이터/아키텍처를 바꿔야 할 만큼 범위가 커지면 현재 gate를 멈추고 새 결정을 먼저 정리한다.

## 검증과 증거의 책임

실행자는 각 CASE의 전제·입력·행동·기대 결과를 실행하고 host/날짜/source/app·fixture·PASS/FAIL/NOT RUN·증거 링크를 기록한다. 사람의 IME/shortcut/사용 안내 확인은 자동화 결과로 대신하지 않는다. 사용자 입력·권한·측정 수단이 없으면 NOT RUN을 유지한다.

자동 계약/성능은 기존 [품질 목표](../architecture/quality-targets.md)의 fixture와 sample을 유지한다. 전체 회귀 필요 범위는 변경 영향과 AGENTS에 따라 결정한다. CLI 성공만으로 데이터 정확성이나 사람 사용성을 추정하지 않으며, 최신 코드 변경 뒤 과거 PASS만으로 READY-05를 닫지 않는다.

프로세스 hang·session 종료는 실제 실패/중단으로 남긴다. 기존 timeout·출력 상한·serial 실행을 유지하고 자기 소유 child만 정리한다. host 장애를 앱 원인 또는 해결 완료로 단정하지 않는다. 재현 조건이 없으면 해당 필수 CASE는 미완료다.

## 리소스·일정·후속 task 경계

[시스템 리소스 절차](../architecture/system.md#기존-리소스-재사용과-교체)에 따라 기존 cache·고정 app/DMG·기존 runner를 재사용한다. 새 정상 산출물 검증 후 이전 실행 파일/staging·소유 fixture를 정리하고 readback을 기록한다. 기존 정상본을 검증 전에 지우지 않는다.

고정 납기·예산·관찰 기간은 정하지 않았다. 단계는 날짜가 아닌 의존 순서다. 현재 로컬 리소스 외 구매·서버/계정 설치를 선행 조건으로 만들지 않는다.

현재 착수 범위는 **READY-03의 버전 비교·복원·삭제와 중단 복구**다. 선행 인수와 실행 순서는 [상세 태스크](../../.tasks/task-list.md), 각 단계의 합격 기준은 [개발 계획](../../.tasks/plan.md)에 연결한다.

계획의 작성 완료와 READY-01~05의 실행 완료, 그리고 공개 출시 승인은 각각 별개다.
