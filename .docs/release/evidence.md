# 구현·릴리스 검증 기록

목적: 실제 실행 증거의 범위와 한계를 소유한다. 상태 정리일: 2026-11-23. 실행 기준은 [실사용 계획](../plans/macos-personal-readiness.md), 지원/구현 경계는 [기능 지도](../product/capabilities.md)를 따른다. 아래 과거 완료 기록과 현재 진행 중인 인수를 구분한다.

2026-11-03 사용자 선택으로 완료 기록 117개를 [.tasks/phase030](../../.tasks/phase030/README.md)에 보관했다. [현재 개발 계획](../../.tasks/plan.md)의 READY-01~05는 2026-11-30 완료했다. 과거 제품 검증 결과는 당시 증거로 보존한다.

<a id="현재-인수--ready-03-진행-중"></a>

<a id="현재-인수--ready-04-진행-중"></a>

## 현재 인수 — READY-05 진행 중

2026-11-30 최종 인수 완료. 최신 source `d2cef127…`·app `dafa5b47…`·DMG `3570a5ee…`에서 패키지 5단계와 대규모 화면 검증이 통과했다. 사람의 한글 입력·두 줄·종료, 손상 이력 안내와 데이터 보존을 확인했으며 최종 조건별 결과와 과거 실패의 한계는 [최종 감사](../../.tasks/task0021-0001.md)에 기록한다. 아래의 이전 진행 상태는 당시 관찰 기록이다.

2026-11-29 추가한 시작 복구 안내를 같은 Mac에서 확인했다. 문서의 이전 버전 본문과 메타데이터를 각각 별도의 합성 저장소에서 누락시킨 뒤 실제 안내를 읽고 종료했다. 기존 문서·버전 이력·현재 버전 포인터·백업은 바이트 단위로 일치했다. 별도의 정상 저장소에서는 저장 뒤 종료·재시작하고 문서와 스냅샷을 대조했다. 자동 패키지의 초기 초점 및 1만 노드 성능 검증은 아직 마감하지 않았다. [시작 복구 검증 기록](../../.tasks/task0020-0001.md)

| 사례 | 현재 판정과 직접 근거 | 남은 범위 |
| --- | --- | --- |
| CASE-MAC-001 | PASS: [초기화·격리·canary 재시작/readback](../../.tasks/task0002-0002.md), [기준 artifact](../../.tasks/task0001-0001.md). 사람 입력 인수가 아닌 관찰 수단 확보 | 현재 source의 최종 package/사람/lifecycle 인수와 구분 |
| CASE-MAC-002 | PASS: [기본 편집·원문 취소](../../.tasks/task0003-0001.md), [흰 화면 회복](../../.tasks/task0003-wikilink-white-accepted-human.json), [실제 한글·keyboard 추천 선택](../../.tasks/task0003-suggestion-keyboard-human.json)·[pointer 선택](../../.tasks/task0003-suggestion-pointer-human.json). [저장 대조](../../.tasks/task0003-recovery-revision-recommendation-pointer-accepted-readback.json)에서 선택한 두 대상 링크 각각1개·이전 이력/다른 문서/원본 보존 | [duplicate 보호/임시 제목 복구](../../.tasks/task0003-0009.md)·capture→Inbox·[태그 보존](../../.tasks/task0003-0010.md)·[원문 Apply 잠금/진행 표시의 새 앱 인수](../../.tasks/task0003-0011.md). 사람 조합 응답과 실제 홈 Inbox에서 두 줄 문서 재열기 완료 |
| CASE-MAC-003 | PASS (READY-02): [신규/기존 연결·공유 unlink·좁은 창/keyboard·실제 Preview 열기](../../.tasks/task0004-0001.md), [저장 버전 동기화](../../.tasks/task0004-0003.md), [해제 안내](../../.tasks/task0004-0004.md), [보관 Canvas 재열기](../../.tasks/task0005-0006.md) | 미지원/명시적 열기 실패·재시도 안내의 실제 UI 증거는 첨부 진행 기록 참조. 범위 전체의 동일 기준 최종 인수는 후속 단계에서 확인 |
| CASE-MAC-004 | PASS (READY-02): [route/recent](../../.tasks/task0005-0003.md), [두 단계 Local Graph](../../.tasks/task0005-0004.md), [current 백링크](../../.tasks/task0005-0005.md), [Canvas](../../.tasks/task0005-0006.md), [Graph 필터/태그](../../.tasks/task0005-0007.md)의 actual/readback | 고유·중복 추천과 태그 원문은 관련 실제 증거에서 확인했다. 최신 실제 한글 조합은 CASE-MAC-002에서 확인 |
| CASE-MAC-005/006/008 | CASE-MAC-005 PASS. [두 비교와 조회 전후 보존](../../.tasks/task0006-0001.md), [복원 충돌·단일 버전 추가·재시작](../../.tasks/task0007-0001.md). 006 PASS: [원본 삭제·백업 보존](../../.tasks/task0008-0001.md), [수정 앱의 문서 삭제·재시작](../../.tasks/task0009-0001.md). [008 중단·동일 요청 복구·재시작 PASS](../../.tasks/task0010-0001.md) | 비교·복원·삭제·지원 fault/retry의 새 계획 인수 |
| CASE-MAC-007/009/010 | READY-04 범위 PASS: [창 숨김·사람 단축키와 정상 종료](../../.tasks/task0011-0001.md), [복원·재시작 readback](../../.tasks/task0012-0001.md), [합성 REST의 실제 GUI 종료와 포트 정리](../../.tasks/task0013-0001.md), [안내·keyboard](../../.tasks/task0014-0001.md). 서로 다른 artifact와 fixture의 증거이며 최종 동일 artifact 인증은 아니다. | CASE-MAC-010 최종 전체/성능/package/topology/사람 인수·자원 감사. 이전 초점 실패 원인 미확정과 화면 자동화 host 오류를 구분한다. |

이전 검증 앱은 source `b052ba6a…`와 app `fb326c9d…`였다. 당시 고유 추천을 키보드와 마우스로 선택해 링크가 각각 한 번 저장됐다. 중복 후보는 사용자 확인에서 두 개 모두 선택할 수 없었고, 링크 수가 유지됐다. 임시 제목을 복구한 뒤에도 한 문서의 Graph가 이전 버전에 머물렀다. 당시 기록은 [추천 진행 문서](../../.tasks/task0003-0009.md)와 [저장 대조](../../.tasks/task0003-recovery-revision-recommendation-duplicate-restored-readback.json)에 보존한다.

2026-11-22 새 격리 검증 앱의 첫 기록은 source `d2e1d61a…`, app `4e895d57…`다. 새 문서에서 원문을 한 번 적용한 뒤 별도로 저장하고 초점 복귀·본문·이력·FTS·Graph 일치를 확인했다. 적용 잠금과 진행 표시는 기존 자동 검사의 증거를 유지한다. 실제 기본 한글 입력과 빠른 기록→Inbox를 통한 열기는 확인 대기 중이다. 이전 격리 저장소가 사라져 그 문서의 Graph 복구는 확인할 수 없다. [원문 적용과 새 산출물 검증](../../.tasks/task0003-0011.md#2026-11-22-재개)

첨부 열기 실패 재현 결과와 launcher 수정은 [첨부 진행 기록](../../.tasks/task0004-0001.md#2026-11-22-재개--열기-실패-검증-준비)에 있다. OS 프로세스 생성 성공 뒤 종료 실패를 확인했다. Cargo release에서 Rust 어댑터 3개와 Native 첨부 17개가 통과했고 수정 앱 source `3196a1e3…`, app `fa7ae0d8…`에서 미지원·외부 열기 실패·재시도 안내를 실제 확인했다. 등록한 원본·연결과 현재 문서·이력·FTS/Graph는 보기와 실패 동작 후 보존됐다. READY-02는 PARTIAL이며 READY-03~05의 선행 조건을 유지한다.

새 수정 앱에서 일반 편집 뒤 태그 원문 보존, 중복 제목 안내와 Enter 차단 및 기존 링크의 미해결 상태로의 Graph 갱신을 실제 확인했다. 11월 23일 사용자는 스페이스 전 한글 조합 중 추천이 보인다고 답했다. 단축키로 생성된 Inbox 문서의 최초·현재 원문은 두 줄이며 제목·이력·검색·Graph가 일치한다. 홈 Inbox에서 직접 해당 문서를 열어 저장된 두 줄이 본문에 각각 표시되는 것을 확인했다. [재열기 후 저장 대조](../../.tasks/task0003-resumed-opened-human-inbox-readback.json) [사용자 관찰과 저장 결과](../../.tasks/task0003-human-composition-inbox-result.json) [태그 기록](../../.tasks/task0003-0010.md) · [중복 제목 기록](../../.tasks/task0003-0009.md)

새 source `813f5bc5…`/app `58322400…`에서 자동 package 초기·재시작 두 단계가 통과했다. 빠른 기록→Inbox 열기/완료, 재시작 후 문서·빈 Inbox·첨부·Canvas 메모를 확인했다. 사람 조합·단축키와 전체 릴리스 최종 인수는 별개다. [빠른 기록 재검증](../../.tasks/task0003-0001.md)

일반 문단만 편집했는데 콜아웃 marker가 이스케이프되는 결함을 최신 검증 앱에서 재현했다. 기존 태그 원문 복원과 함께 수정했고 자동 회귀를 통과했다. 수정 앱 source `6ee30103…`/app `ebd491dd…`에서 실제로 다시 편집·저장하고 콜아웃/escaped quote와 코드·태그 원문이 보존된 것을 확인했다. [원문 보존 기록](../../.tasks/task0003-0010.md)

## 마지막 완료 기록 — 2026-10-13

[첨부 A1~A4 계획](../../.tasks/phase030/plan.md)과 [Task077 최종 감사](../../.tasks/phase030/task077.md)는 승인된 같은 Mac 자동 범위에서 완료됐다. 아래 값은 [Task077 final receipt](../../.tasks/phase030/task077-final-release-receipt.json)의 **당시** source/artifact다.

| 식별 | 기록 값 |
| --- | --- |
| source fingerprint / inputs | c58de2a462a9dbcba3ee1cc05be5e96c5f0b18cd1b631e87587feeca2e2e9e36 / 1445 |
| app digest | a42c9bc7869adfa36b55e6145ad0b8aa7bb0c9b16d1cd70aa950bdc505834b85 |
| DMG digest | 069a64624a0b844b7690d5ce2c348e69028e1b3fb0092ca48308b3d630193f8d |
| 범위 | macOS 개발 host·arm64 unsigned·synthetic fixture·자동 package/재시작 |

이번 문서 정리와 이후 파일 mtime만으로 현재 fixed output이 위 artifact와 같다고 단정하지 않는다. 문서/source index가 build fingerprint에 포함될 수 있다. 다음 실행에서 identity를 다시 확인하고 필요하면 별도 receipt를 생성한다. 저장소에 증거가 있다는 사실과 현재 바이너리의 인증은 구분한다.

| 증거 ID | 실행된 결과 | 적용 범위·한계 |
| --- | --- | --- |
| EVID-01 | [task045](../../.tasks/phase030/task045.md) writer/storage 보호, task046~049 runtime/recovery/D1, task050~054 기존 Assets 인수 | current 참조·원본 삭제·missing restore·old/new backup 보호. 승인된 경계 외 모든 장애 인증 아님 |
| EVID-02 | [task076](../../.tasks/phase030/task076.md): 실제 원본 삭제 실패→같은 요청 UI 재시도→완료→restart exact snapshot | checksummed completed journal1개/version1, 삭제 object/metadata/FTS/key 부재, shared Document1·archived Canvas1 보존. Task077과 byte-identical app 근거로 승계 |
| EVID-03 | task077 전체 desktop TS 1134PASS/0FAIL/0skip | 당시 source. 실제 사람 IME·GUI 인수 아님 |
| EVID-04 | [task069](../../.tasks/phase030/task069.md) Rust 2677PASS,503summaries,8Doc-tests,actual exit0 | task077에서 Rust/runtime/manifest unchanged 범위를 확인해 승계. c58에서 재실행한 결과라고 주장하지 않음 |
| EVID-05 | ignored15 분류: dev timing4/helpers2/release-only7/deferred MCP2 | 필요한 helper/release-only는 직접 실행 증거와 대조. 모든 ignored를 성공/동일 제외로 처리하지 않음 |
| EVID-06 | [task057](../../.tasks/phase030/task057.md)~[067](../../.tasks/phase030/task067.md) 실제 release/serial 조회·diff/preview·검색·freshness·links·metadata·Graph/Canvas·Capture·REST/P1 측정 | 각 경계의 source/host/fixture/sample에 귀속. [품질 목표](../architecture/quality-targets.md)의 조건과 대조. 새 측정 아님 |
| EVID-07 | task077 fresh build/DMG 내부 app identity·readback, official5stage PASS | initial/restart/preservation/preservation_restart/rest의 같은 receipt 범위 |
| EVID-08 | task077 actual WebView 1k/5k/10k,3profiles/0findings | 기존 topology sample/budget. query는 presentation fixture, memory는 residentBytes 관찰 proxy |
| EVID-09 | task077 source/링크/색인/자원 감사 PASS | 당시 owned profiles/staging/mount/own app 정리. debug/release/arm64/dist는 서로 다른 config로 유지 |

Native release 측정의 당시 p95 예: current0.495ms/history1.189ms, diff0.347/0.303ms·preview0.486ms, selected search14.508ms·freshness299.942ms, links1.358ms, asset list1.721ms/detail0.285ms. 이는 task057~061 각각의 서로 다른 fixture/측정 source 결과이며 단일 최신 app의 전체 성능 표가 아니다.

## 실패·역사와 원본 보존

[이관 전 전체 릴리스 문서](../archive/2026-11-02/MVP_RELEASE.md)에 이전 phase receipt·FAIL·진단 경과·당시 한계가 남아 있다. 최신 판정은 이 문서이며 보관본의 “현재 진행 중/남은 task077” 표현은 과거 상태다.

task074의 초기 실제 package FAIL·LaunchServices 비교 실패와 이후 focus 진단을 삭제하거나 단발 PASS로 덮지 않았다. 이후 공식5stage와 task076 실제 재시도, task077 final 인수가 통과한 경계를 구분한다. 재기동으로 이전 /tmp 원본 로그·synthetic profile 일부가 소실됐으며 task/receipt의 영속 기록만 승계한다. 소실 로그를 복구·재실행한 것으로 기록하지 않는다.

이전 Task020/phase012/phase014/phase027 등 source/app/DMG receipt와 성능 수치는 해당 당시 artifact에만 귀속한다. 새 문서 구조가 과거 receipt 내용이나 .tasks history를 수정하지 않는다.

## 아직 인증하지 않은 범위

- 현재 계획 전체 완료와 CASE-MAC-007~010의 남은 필수 인수. 위 PARTIAL/NOT RUN과 진행 문서의 증거를 따른다. 과거 사람 입력 결과를 수정 앱의 새 추천/IME 결과로 재사용하지 않는다.
- 다른 컴퓨터/clean macOS26 설치, production Keychain 실제 계정, 서명/notarization/updater·공개 배포·최종 RC.
- 모든 Markdown/파일 형식·모든 장애 조합·실제 개인 데이터 장기 사용.
- WindowServer/session 장애의 직접 원인, 프로젝트 무관성, 해결 또는 host 안정성.
- MCP·원격/shared/신규 API·AI 제품·타 플랫폼 인증.

새 검증 후에는 source/app/fixture별 PASS/FAIL/NOT RUN과 evidence를 덧붙이고 기능 상태를 갱신한다. 공개 출시 완료로 자동 승격하지 않는다. 필수 gate의 실패/미실행을 문서/checkbox/aggregate 테스트 수로 면제하지 않는다.
