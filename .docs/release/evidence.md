# 구현·릴리스 검증 기록

목적: 실제 실행 증거의 범위와 한계를 소유한다. 상태 정리일: 2026-11-04. 실행 기준은 [실사용 계획](../plans/macos-personal-readiness.md), 지원/구현 경계는 [기능 지도](../product/capabilities.md)를 따른다. 아래 과거 완료 기록과 현재 진행 중인 인수를 구분한다.

2026-11-03 사용자 선택으로 완료 기록 117개를 [.tasks/phase030](../../.tasks/phase030/README.md)에 보관했다. [현재 개발 계획](../../.tasks/plan.md)은 READY-01을 마치고 READY-02를 실행 중이다. 과거 제품 검증 결과는 당시 증거로 보존한다.

## 현재 인수 — READY-02 진행 중

| 사례 | 현재 판정과 직접 근거 | 남은 범위 |
| --- | --- | --- |
| CASE-MAC-001 | PASS: [초기화·격리·canary 재시작/readback](../../.tasks/task0002-0002.md), [기준 artifact](../../.tasks/task0001-0001.md). 사람 입력 인수가 아닌 관찰 수단 확보 | 현재 source의 최종 package/사람/lifecycle 인수와 구분 |
| CASE-MAC-002 | PARTIAL: [기본 편집·원문 취소](../../.tasks/task0003-0001.md), [흰 화면 회복](../../.tasks/task0003-wikilink-white-accepted-human.json), [실제 한글·keyboard 추천 선택](../../.tasks/task0003-suggestion-keyboard-human.json)·[pointer 선택](../../.tasks/task0003-suggestion-pointer-human.json). [저장 대조](../../.tasks/task0003-recovery-revision-recommendation-pointer-accepted-readback.json)에서 선택한 두 대상 링크 각각1개·이전 이력/다른 문서/원본 보존 | [duplicate 보호/임시 제목 복구](../../.tasks/task0003-0009.md)·capture→Inbox·[태그 보존](../../.tasks/task0003-0010.md)·[원문 Apply 잠금/진행 표시의 새 앱 인수](../../.tasks/task0003-0011.md). 완료한 하위 기준으로 전체 CASE를 통과시키지 않음 |
| CASE-MAC-003 | PARTIAL: [신규/기존 연결·공유 unlink·좁은 창/keyboard·실제 Preview 열기](../../.tasks/task0004-0001.md), [저장 버전 동기화](../../.tasks/task0004-0003.md), [해제 안내](../../.tasks/task0004-0004.md), [보관 Canvas 재열기](../../.tasks/task0005-0006.md) | 실제 미지원/명시 open 실패 안내. 자동 typed 상태 검사는 실제 UI/사람 결과와 구분 |
| CASE-MAC-004 | PARTIAL: [route/recent](../../.tasks/task0005-0003.md), [두 단계 Local Graph](../../.tasks/task0005-0004.md), [current 백링크](../../.tasks/task0005-0005.md), [Canvas](../../.tasks/task0005-0006.md), [Graph 필터/태그](../../.tasks/task0005-0007.md)의 actual/readback | 추천의 unique/duplicate 실제 선택 및 현재 canonical tag 보존 수정 인수 |
| CASE-MAC-005/006/008 | NOT RUN: READY-03 선행 READY-02 미완료 | 비교·복원·삭제·지원 fault/retry의 새 계획 인수 |
| CASE-MAC-007/009/010 | NOT RUN: READY-04/05 본 인수 미착수. 앞 단계의 개별 재시작/geometry 결과는 전체 CASE 합격이 아님 | 정상 lifecycle·backup/REST·안내·최종 전체/성능/package/topology/자원 감사 |

현재 실행 앱은 [새 receipt](../../.tasks/task0003-wikilink-white-release-receipt.json)·[bundle 검증](../../.tasks/task0003-wikilink-white-bundle-verification.json)의 source `b052ba6a…`/1473 inputs·app `fb326c9d…`·DMG `2ba344eb…`다. [실행 기록](../../.tasks/task0003-wikilink-white-fixed-app.json)과 [재시작 readback](../../.tasks/task0003-recovery-revision-recommendation-white-restart-readback.json)은 저장된 `[[인수]]`1개·D72bytes/history26, 다른3문서/current/history/FTS/Graph·공유 원본 보존을 확인한다. [사람 재열기 뒤 관찰](../../.tasks/task0003-recovery-revision-recommendation-white-accepted-readback.json)도 같은 원문/이력 no-write다. 이 앱은0010 태그 보존 수정도 포함한다. 고정 app/DMG는 각1개·이전 staging0이며 source/artifact verifier PASS다. 최종5stage/전체 성능 인수는 아직 아니다.

이후 사용자 요청으로 [원문 Apply 피드백](../../.tasks/task0003-0011.md)을 구현했다. 해당 source의 즉시 잠금/최신 초안/실패·stale 경계67PASS·직접 소비자16PASS와 frontend Apply/저장 payload/재열기 진단은 자동 증거다. 이 후속 수정은 현재 appfb326c9d에 미반영이므로 위 receipt를 현재 작업 트리 전체의 일치 증거로 사용하지 않는다. 현재 사람의 중복 추천 검사 입력을 보호하며, 응답 뒤 고정 artifact 교체/실제 피드백을 확인한다.

추천 title 경계의 Native5·adapter10·TS32+18PASS와 흰 화면의 full React/presenter 재현 RED→직접82+소비자40PASS는0003-0009, 태그 원문 보존의 격리 codec/실제 Crepe·core mount/export/format37PASS는0003-0010의 해당 source에 귀속한다. 흰 화면은 Native unresolved target의 명시 label과 identity가 같아 renderer guard가 던지는 예외로 재현했다. 표시 문구만 구분하며 guard/저장 원문/identity·edge는 유지한다. 수정 앱 재열기·실제 keyboard/pointer 추천 선택·한글 입력은 사람 응답/저장 대조로 확인했다. 현재는 중복 제목 보호 검사의 임시 제목 준비 응답을 기다린다. UI host 불가를 제품/OS 장애 원인이나 자동 실제 입력 PASS로 해석하지 않는다. 전체 계획은 미완료이며 READY-03~05 gate를 유지한다.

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

- 현재 계획 전체 완료와 CASE-MAC-002~010의 남은 필수 인수. 위 PARTIAL/NOT RUN과 진행 문서의 증거를 따른다. 과거 사람 입력 결과를 수정 앱의 새 추천/IME 결과로 재사용하지 않는다.
- 다른 컴퓨터/clean macOS26 설치, production Keychain 실제 계정, 서명/notarization/updater·공개 배포·최종 RC.
- 모든 Markdown/파일 형식·모든 장애 조합·실제 개인 데이터 장기 사용.
- WindowServer/session 장애의 직접 원인, 프로젝트 무관성, 해결 또는 host 안정성.
- MCP·원격/shared/신규 API·AI 제품·타 플랫폼 인증.

새 검증 후에는 source/app/fixture별 PASS/FAIL/NOT RUN과 evidence를 덧붙이고 기능 상태를 갱신한다. 공개 출시 완료로 자동 승격하지 않는다. 필수 gate의 실패/미실행을 문서/checkbox/aggregate 테스트 수로 면제하지 않는다.
