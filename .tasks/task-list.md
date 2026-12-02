# 개발 계획 상세 태스크 목록
계획: [plan.md](plan.md)
작성: 2026-11-03 / 실행 상태와 의존성의 기준

## 목표 커버리지
- AC-01 / READY-01 / CASE-MAC-001 → 0001, 0002
- AC-01 새 release 빌드의 확인된 호환성 선행 조건 → 0022 → 0002
- AC-02 / READY-02 / CASE-MAC-002~004 → 0003, 0004, 0005
- AC-03 / READY-03 / CASE-MAC-005/006/008 → 0006~0010
- AC-04 / READY-04 / CASE-MAC-007/009/010 안내 → 0011~0014
- AC-05 / READY-05 / QUAL-01~16·topology·최종 CASE 전체 → 0015~0021

공통 기준은 [AGENTS](../AGENTS.md), [인수 명세](../.docs/plans/macos-personal-readiness.md), plan C1~C7이다. 자동/사람 필수 하위 결과를 구분하고 선행 필수 검증의 미실행·실패를 면제하지 않는다. 같은 phase의 독립 task는 진행할 수 있지만 phase gate를 건너뛰지 않는다. 표준 명령은 plan, 실제 명령·결과·수정 경계는 진행 문서에 기록한다. 현재 상태는 작성한 진행 문서의 실제 증거와 대조한다.

## 0001: 기존 artifact·도구·자원 기준선
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 1 / AC-01, CASE-MAC-001
- 목표: 기존 source/app/DMG와 receipt의 실제 일치 여부 및 도구·소유 자원을 판별한다.
- 개발 방향: scripts release identity·고정 output read-only 확인. 불일치를 보존하고 새 build 필요성을 판정한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 없음

### 인수 기준과 검증
- [x] 0001-A: 현재 source 불일치와 기존 artifact 존재·자원/process를 직접 판정했다. 과거 receipt 인증을 승계하지 않으며 정상본을 보존했다. 실제 증거는 진행 문서·baseline JSON 참조.

### 진행 문서
- [x] [task0001-0001.md](task0001-0001.md): 현재 artifact/receipt·소유 자원 기준선

## 0002: 격리 앱 초기화와 durable 관찰 수단
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 1 / AC-01, CASE-MAC-001
- 목표: owned synthetic profile에서 자동 초기화와 current/version/asset/Canvas/journal readback을 확보한다.
- 개발 방향: 기존 bootstrap/probe/profile 경계를 재사용하고 실제 부족한 격리·관찰 수단만 TDD로 보완한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0001, 0022

### 인수 기준과 검증
- [x] 0002-A: 격리 소유권·identity·자동 store/index 초기화 및 같은 profile 저장/재실행의 canonical/current/version/FTS/journal exact readback PASS. 실제 증거는 두 진행 문서와 전후 JSON 참조. 사람 입력과 연결 패널 등 다른 CASE의 기능 합격을 의미하지 않는다.

### 진행 문서
- [x] [task0002-0001.md](task0002-0001.md): 일반 앱의 소유 임시 profile 실행 경계
- [x] [task0002-0002.md](task0002-0002.md): 일반 앱 초기화·canary 저장·durable readback/재실행

## 0003: 실제 capture·한글 편집·원문 적용/취소
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 2 / AC-02, CASE-MAC-002
- 목표: 같은 앱에서 실제 단축키·한글 composition과 modal 적용/취소가 canonical 원문을 보존한다.
- 개발 방향: Milkdown/CodeMirror/presentation·Tauri authoring의 직접 실패를 재현 후 최소 보완한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0002

### 인수 기준과 검증
- [x] 0003-A: 사람 hotkey/IME와 자동 계약을 별도 판정한다. 중복·손실·취소 저장·unsupported 손실 없이 canonical digest/title/reopen 일치. 사람 미입력은 NOT RUN. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0003-0001.md](task0003-0001.md): 같은 검증 앱에서 사람 단축키/한글 조합 확인 대기
- [x] [task0003-0002.md](task0003-0002.md): 사람 입력과 구분한 자동 편집·원문 modal 계약 기준선
- [x] [task0003-0003.md](task0003-0003.md): 빠른 입력 저장 뒤 projection publication·주 화면 갱신
- Inbox 항목의 current 제목·명시 열기·삭제 guard는0003-0004에서 구현하고 직접 회귀를 통과했다. 실제 같은 앱에서 Inbox→문서 열기와 사람 편집 인수는 여전히 미확인이다.
- [x] [task0003-0004.md](task0003-0004.md): Inbox의 현재 제목·명시 문서 열기·삭제 guard
- [x] [task0003-0005.md](task0003-0005.md): 새 빠른 입력 상태/IME 자동 guard와 실제 기본 한글 정상 저장 확인
- [x] [task0003-0006.md](task0003-0006.md): 저장 후 숨김·단일 빈 창·클릭 없는 초점의 실제 확인
- [x] [task0003-0007.md](task0003-0007.md): 기존 저장 p95 초과 원인 진단과 사용자 승인한 release 필수/debug 기능 검사 분류
- [x] [task0003-0008.md](task0003-0008.md): 원문 LF 보존·줄바꿈 표시 수정과 기본 한글/실제 재열기 확인
- [x] [task0003-0009.md](task0003-0009.md): 실제 추천 선택·중복 제목 보호와 사람 조합/Inbox 후속 인수
- [x] [task0003-0010.md](task0003-0010.md): 다른 문단 편집 때 변경하지 않은 줄 첫머리 태그/literal 원문 보존
- [x] [task0003-0011.md](task0003-0011.md): 사용자 요청한 원문 적용 클릭 즉시 잠금·진행 표시·단일 적용과 실패 초안 보존
- 현재: 사용자가 두 줄 표시/기본 한글을 확인해 줄바꿈 인수는 해소됐다. 문서 undo/redo·Cmd+S·원문 modal과 나머지 Phase2 실제 인수를0003-0001에서 계속한다. [과거 감사](task0003-newline-blocked-audit.json)는 당시 기록이며 Phase2 gate/후속 의존성은 유지한다.
- 후속 입력 인수: 새 draft의 이전 Saved/open 해제와 IME Command+Enter guard는0003-0005에서 자동5PASS다. 수정 artifact의 실제 사람 입력·조합·문서 저장 인수는 계속 미완료다.
- 현재 인수: 기본 한글/줄바꿈·capture 숨김/빈 창/focus와 문서 undo/redo·⌘S는 실제 응답/9문서 readback으로 확인했다. source modal/unsupported·추천·실제 Inbox/route와 다른 CASE는 미완료다.0004/0005의 자동 PASS로 인수를 대체하거나 Phase3 의존성을 우회하지 않는다.
- 원문 후속: 취소/Esc는 실제 응답과 no-write readback PASS다. 적용 요청 뒤 ⌘S 무반응 보고와 추가 fragment 미저장을 확인했다.0003-0001에서 원문 창/저장 상태를 확인 중이며, 격리 Apply/저장 버튼/fallback PASS를 실제 문제 해결로 대체하지 않는다.
- 명시 적용 응답 뒤: 창 닫힘/문구 표시와 current71bytes/history10·기존 이력/9문서 projection 보존은 확인했다. 요청 전체 fragment/marker는 없어 실제 입력 범위를 확인 중이다. source 전체 원문 보존 인수는 아직 미수락이다.
- 현재 차단:0003-0009의 실제 추천/한글 입력 응답과 UI host를 기다린다.0010의 자동 수정37PASS는 앱 미반영이며 보호 중인 앱의 교체/actual readback은 응답 뒤 진행한다. [연속3턴 감사](task0003-recommendation-blocked-audit.json)에 따라 전체 goal은 Blocked다. 과거9문서 인수와 새4문서 actual source 보존을 구분하고 기존 PASS는 유지한다.
- 사용자 보고 후 재개: `[[인수]]` 입력 직후 왼쪽 메뉴까지 전체 흰 화면이다.0003-0009에서 user FAIL과 live process/저장 상태를 보존하고 재현/수정한다. 위 blocked 기록은 당시 상태이며 현재 입력 결과를 PASS로 처리하지 않는다.
- 흰 화면 후속:0003-0009의 표시 수정122PASS·appfb326c9d 재실행 뒤 사용자 재열기 정상 응답과4문서/no-write readback으로 해당 결함은 해소했다. 실제 미완성 prefix의 추천 선택·duplicate guard·Inbox·0010 actual 인수는 남긴다.
- 추천 후속:0003-0009에서 실제 한글·추천 표시·↓/Enter 선택/저장 정상과 canonical ‘인수 기준선’ 링크1개/기존 이력 보존을 확인했다. keyboard 하위 기준만 완료하며 마우스 선택·duplicate guard·Inbox와0010 actual은 남긴다.
- 마우스 후속:0003-0009에서 실제 마우스 선택/저장과 canonical ‘원문 보존 검증’ 링크1개·기존 keyboard 링크/이력 보존을 확인했다. unique 두 입력 방식은 완료다. C 첫 줄의 임시 중복 제목 준비를 요청했으며 duplicate guard·원상 복구·Inbox·0010 actual은 남긴다.

- 2026-11-22 재개: 새 소유 profile에서 HEAD의 unsigned 앱을 실행했고 0003-0011의 1회 클릭 적용·별도 저장·current/이력/FTS/Graph 일치를 확인했다. 실제 입력과 Inbox를 요청해 응답을 기다린다.

- 2026-11-23 AC-02 완료. 실제 단축키·조합과 홈 Inbox 재열기, 두 줄 표시 및 원문 일치를 확인했다.

## 0004: 첨부 공유·연결 해제·inspector 인수
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 2 / AC-02, CASE-MAC-003
- 목표: 신규/기존 첨부 연결·preview/open·unlink 후 공유 Document/Canvas 참조와 원본이 유지된다.
- 개발 방향: 기존 assets usecase/UI·narrow geometry·keyboard 경계를 검사하고 실제 실패만 수정한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0002

### 인수 기준과 검증
- [x] 0004-A: 실제 app·Native readback에서 association/원본/공유 참조 보존, 넘침·가려진 action·허위 열기 성공 없음. 사람/자동 결과 구분. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0004-0001.md](task0004-0001.md): 첨부 UI/transport·geometry 자동 경계와 actual 인수 공백
- [x] [task0004-0002.md](task0004-0002.md): 첨부 Native 등록·조회·공유 원본/재시작 계약 기준선
- [x] [task0004-0003.md](task0004-0003.md): 실제 신규 첨부 뒤 authoring expected version 불일치·저장 실패 수정과 등록/연결/해제 후속 저장 인수
- [x] [task0004-0004.md](task0004-0004.md): 연결 해제 후 본문 이미지 placeholder의 잘못된 로딩 안내 수정
- 현재: 실제 첨부 등록/선택·공유 참조와 원본·보관 Canvas 재시작·좁은 창/키보드·정상 Preview 열기를 확인했다. 수정 앱의 미지원 및 열기 실패/재시도 안내와 no-write 대조로 마지막 하위 기준을 마감했다. 최종 한 산출물의 전체 릴리스 인수와 구분한다.

## 0005: 같은 문서 검색·관계 탐색·공통 shell
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 2 / AC-02, CASE-MAC-004
- 목표: route를 바꿔도 같은 current 제목/문서와 root recent·Document 재개가 일치한다.
- 개발 방향: Search/link/Graph/Canvas·root shell의 현재 authority와 선택/열기 계약을 검증한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0002

### 인수 기준과 검증
- [x] 0005-A: 삭제/stale 재노출·ID label·임의 duplicate-title 연결·선택만으로 write 없음. canonical 제목/관계와 route 결과 일치. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0005-0001.md](task0005-0001.md): 일반 앱 연결 조회 오류의 원인과 직접 소비자 회귀
- [x] [task0005-0002.md](task0005-0002.md): 대상 Local Graph의 incoming relation 보완·실제 앱 인수
- [x] [task0005-0003.md](task0005-0003.md): route·root recent·문서 재개의 자동 계약과 실제 같은 앱 인수
- [x] [task0005-0004.md](task0005-0004.md): Local Graph의 실제 두 단계·current authority·조회 한도
- [x] [task0005-0005.md](task0005-0005.md): 백링크 source의 current version·관계 authority와 실제 제목 변경/연결 제거
- [x] [task0005-0006.md](task0005-0006.md): 보관 Canvas만 남은 세션의 picker와 명시적 읽기 전용 열기
- [x] [task0005-0007.md](task0005-0007.md): current 지도 필터·태그 query/노드의 실제 표시와 no-write 인수
- incoming/depth2/current backlink guard의 core·Native 자동 계약은0005-0004/0005에서 통과했고 app1fd8e752에 반영했다. 남은 검증은 같은 앱의 실제 incoming/두 단계·backlink 표시와 route별 root recent·현재 제목/선택·필터 인수다. 자동 PASS로 전체0005를 닫지 않는다.
- Native UI 재연결: 같은 최신 app25ae의 새2문서 fixture에서 incoming/backlink·전역Graph2nodes/1edge,6route root recent 동일·명시 검색·Document 마지막 문서 재개를 실제 확인했다.0005-0003의 목표만 완료하며 depth2/선택·나머지0005는 열어 둔다.
- 후속3문서: incoming depth1→2와 activation no-write, source 제목 변경/백링크 열기·연결 제거 뒤 제외를 actual UI+current/history/FTS/Graph readback으로 확인해0005-0002/0004/0005를 완료했다. 상위0005는 중복 제목 추천·Canvas 선택/명시 열기·current filter/태그 실제 인수가 남아 In Progress다. 기존 완료 문서의 합계로 전체를 닫지 않는다.


- 2026-11-22 마감: 실제 추천의 중복 선택 차단과 최신 Graph의 미해결 링크는 [0003-0009](task0003-0009.md), 태그 원문은 [0003-0010](task0003-0010.md)에 연결한다. 기존 0005-0003/0004/0005/0006/0007의 route·current/stale·no-write·Canvas·필터 실제 결과와 유지된 관련 계약을 대조해 0005-A를 확인했다. 실제 IME는 CASE-MAC-002에서 별도 확인한다.

## 0006: 명시 version diff의 정확성
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 3 / AC-03, CASE-MAC-005(diff)
- 목표: 두 diff 입력 형태가 동일/빈/중간 삽입·삭제/Unicode에서 정확하고 결정적이다.
- 개발 방향: 기존 sequence diff usecase·Native adapter, 사람 비교와 exact suffix 검사를 연결한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0003, 0004, 0005

### 인수 기준과 검증
- [x] 0006-A: current↔version/version↔version 구분, 한 줄 삽입이 동일 suffix를 바꾸지 않음. 원문/첨부 association 차이와 no-write를 판정. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0006-0001.md](task0006-0001.md): 명시 비교와 조회 전후 보존

## 0007: preview·stale conflict·append-only 복원
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 3 / AC-03, CASE-MAC-005(restore)
- 목표: stale preview는 write 없이 거부되고 정상 복원은 새 version·일치 projection/association을 만든다.
- 개발 방향: restore preview/apply·expected-version·journal/replay·durable readback 경계를 재사용한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0006

### 인수 기준과 검증
- [x] 0007-A: Conflict no-write, 과거/직전 snapshot 보존, 같은 operation 중복 append 없음, current/title/assets/projection 재시작 일치. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0007-0001.md](task0007-0001.md): 복원 충돌과 새 버전 저장

## 0008: D1 원본 삭제와 old/new backup·missing restore
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 3 / AC-03, CASE-MAC-006(asset)
- 목표: current Document/보관 Canvas 참조 중 삭제가 차단되고 참조0 삭제 후 history/기존 backup이 보존된다.
- 개발 방향: 별도 synthetic asset에서 eligibility·delete·backup membership·missing-target preflight를 검증한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0007

### 인수 기준과 검증
- [x] 0008-A: 두 참조 authority guard·object/metadata/FTS 부재·history/B0 불변·새 backup 삭제 bytes 제외·BlockedMissingAssets no-write. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0008-0001.md](task0008-0001.md): 삭제 차단과 백업 보존

## 0009: current 문서 삭제와 current 탐색 일관성
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 3 / AC-03, CASE-MAC-006(document)
- 목표: exact expected current 삭제 뒤 current/Inbox/Graph가 정리되고 history/공유 원본은 보존된다.
- 개발 방향: 기존 delete command·fan-out/pointer·root UI selection의 guard/성공 후 refresh를 확인한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0007

### 인수 기준과 검증
- [x] 0009-A: stale no-write·성공 후 restart not-found·history 보존·Graph 부활 없음. 실패 전 current/selection을 지우지 않음. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0009-0001.md](task0009-0001.md): 현재 문서 삭제와 읽기 모델 정리

## 0010: 지원 fault 지점의 같은 요청 복구
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 3 / AC-03, CASE-MAC-008
- 목표: 지원 중단 지점에서 실패·같은 operation 재시도·restart가 exact 저장 결과와 안내를 반환한다.
- 개발 방향: 기존 bounded synthetic fault harness로 등록/삭제·restore switch·delete fan-out을 검증한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0007, 0008, 0009

### 인수 기준과 검증
- [x] 0010-A: orphan/중복 version·association/허위 성공 없음. journal terminal·원본/FTS/참조 보존·typed recovery/selection 확인. 미지원 지점은 NOT RUN 후 좁은 도구 보완. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0010-0001.md](task0010-0001.md): 중단 복구와 재시도

## 0011: 창 숨김·정상 종료·shortcut lifecycle
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 4 / AC-04, CASE-MAC-007(lifecycle)
- 목표: close/reopen과 explicit quit/relaunch가 구분되고 shortcut/hook·capture가 중복되지 않는다.
- 개발 방향: 기존 Tauri CloseRequested/ExitRequested·quick_capture_host의 production-equivalent 경로를 관찰한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0006, 0007, 0008, 0009, 0010

### 인수 기준과 검증
- [x] 0011-A: 실제 사람 hotkey·정상 종료와 재시작 등록·저장/readback 보존. OS 등록 해제의 직접 계측은 별도 수행하지 않았으며 정상 종료와 재등록 결과를 기록했다. 최종 artifact 인수는 0020에서 판정한다.

### 진행 문서
- [x] [task0011-0001.md](task0011-0001.md) 창 숨김과 정상 종료

## 0012: workspace backup 복구·재시작 readback
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 4 / AC-04, CASE-MAC-007(data)
- 목표: 별도 owned profile에 backup을 복구해 다시 실행해도 문서/history/assets/Canvas/Inbox가 일치한다.
- 개발 방향: 기존 backup restore·restart·catalog/query reader를 사용하고 source backup의 불변성을 확인한다.
- 2026-11-24 사용자 승인: 복원 기록에 재생성 진행 상태를 추가해 중단 복구와 완료 판정을 명시한다. 이전 기록 호환과 원본 안전을 유지한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0006, 0007, 0008, 0009, 0010

### 인수 기준과 검증
- [x] 0012-A: current/version/title·asset bytes/association·Canvas geometry·Inbox/recent·Search/Graph readback 및 backup 불변. 증거별 fixture와 artifact 구분은 진행 문서 참조.
- [x] 0012-B: 재생성 이전 완료 금지, 기존 기록 호환, 재생성 중 재시작과 재시도, 원본 보존 및 완료 이력 유지.

### 진행 문서
- [x] [task0012-0001.md](task0012-0001.md): 복원·재생성·재시작 정합성

## 0013: 기존 opt-in REST lifecycle·guard
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 4 / AC-04, CASE-MAC-009
- 목표: 기본 off·synthetic enable/read/search/disable·quit에서 기존 접근 계약과 listener cleanup이 유지된다.
- 개발 방향: 기존 local REST/access adapter와 in-memory synthetic credential로만 영향 회귀한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0006, 0007, 0008, 0009, 0010

### 인수 기준과 검증
- [x] 0013-A: loopback/권한/결과 유지·listener 잔여 없음·신규 endpoint 없음. 실제 Keychain 인증과 구분. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0013-0001.md](task0013-0001.md): 격리 REST와 정상 종료

## 0014: 실제 오류 행동·안내·keyboard 일치
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 4 / AC-04, CASE-MAC-010(안내)
- 목표: 사용자 설명이 제목 변경·unlink/delete·fallback·복원 차단·hide/quit의 실제 행동과 일치한다.
- 개발 방향: 기존 UI label/error presenter와 사용자 안내만 실제 실행 결과에 맞춰 보완한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0011, 0012, 0013

### 인수 기준과 검증
- [x] 0014-A: 사람 keyboard/focus/narrow·안내와 직접 회귀·실제 동작을 진행 문서에서 대조했다. 최신 동일 artifact 사람 인수는 0020에서 별도다.

### 진행 문서
- [x] [task0014-0001.md](task0014-0001.md): 공통 사이드바와 안내

## 0015: 최종 Rust 계약 회귀
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 5 / AC-05
- 목표: 최종 runtime/source의 전체 Rust 필수 계약이 통과하고 ignored가 올바르게 분류된다.
- 개발 방향: 직접 계약 뒤 workspace -j1/serial 실행, helper/release-only/deferred를 대조한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0014

### 인수 기준과 검증
- [x] 0015-A: topology 검증 경로 변경 후 현재 source의 전체 회귀를 다시 통과했다. 이전 PASS와 실패는 진행 문서에 보존한다.

### 진행 문서
- [x] [task0015-0001.md](task0015-0001.md): 전체 Rust 계약과 ignored 분류
- 필수 분류 대조: 사용자 승인한 [capture build 분류](task0003-0007-profile-decision.md)의 시간1개는 debug에서만 release-only ignored다. 기능17개와 release18개 실행을 대조하고 미실행을 PASS로 처리하지 않는다.

## 0016: 최종 desktop TS·browser 회귀
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 5 / AC-05
- 목표: 최종 assets/source의 전체 desktop 계약·browser geometry가 통과한다.
- 개발 방향: UI build 뒤 전체 TS serial·실제 Chrome/Chromium required 회귀 실행.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0014

### 인수 기준과 검증
- [x] 0016-A: topology 검증 경로 변경 후 전체 TS·필수 Chromium 회귀를 다시 통과했다.

### 진행 문서
- [x] [task0016-0001.md](task0016-0001.md): desktop 전체 회귀

## 0017: 조건별 release 성능 인수
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 5 / AC-05, QUAL-01~16
- 목표: 각 기존 경계가 정확한 결과와 원래 fixture/sample/budget을 만족한다.
- 개발 방향: phase030/task057~067 직접 명령을 현재 source에서 release/serial로 재현한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0015, 0016

### 인수 기준과 검증
- [x] 0017-A: current/history·diff/preview·10k/freshness·link/assets·Graph/Canvas/Capture/REST/P1의 기존 조건·결과와 p95를 [진행 문서](task0017-0001.md)에서 대조했다.

### 진행 문서
- [x] [task0017-0001.md](task0017-0001.md): 기존 조건별 release 성능
- Capture 필수 명령: `cargo test -p cabinet-desktop-shell --release --locked --offline -j1 --test quick_capture_runtime_tests -- --test-threads=1 --nocapture`.20warmup/200samples·p95≤300ms와18개/0ignored를 확인한다. 중간0003 측정은 최종 source의0017 인수를 대체하지 않는다.

## 0018: 최종 동일 receipt app·DMG·5stage
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 5 / AC-05
- 목표: 최종 source와 고정 unsigned app/DMG의 identity가 일치하고 공식 initial/restart/preservation/REST를 통과한다.
- 개발 방향: 기존 transactional build와 no-rebuild package probe를 순차 실행한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0017

### 인수 기준과 검증
- [x] 0018-A: topology 검증 경로 변경 후 동일 source/app/DMG·5단계 결과를 다시 확인했다. 이전 결과는 보존한다.

### 진행 문서
- [x] [task0018-0001.md](task0018-0001.md): 최종 app·DMG 및 package 검증

## 0019: 같은 app 실제 WebView topology 인수
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 5 / AC-05, topology 계약
- 목표: 같은 final app에서 실제 1k/5k/10k topology·dispose·memory proxy budget이 유지된다.
- 개발 방향: 기존 measured runner와 sample/route/resize/dispose 기준을 그대로 적용한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0018

### 인수 기준과 검증
- [x] 0019-A: 3profiles/0findings·정확한 identity·지표·owned profile cleanup과 fixture query/residentBytes proxy 한계를 진행 문서에 기록했다.

### 진행 문서
- [x] [task0019-0001.md](task0019-0001.md): 최종 앱 topology

## 0020: 최종 같은 artifact 사람 인수
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 5 / AC-05, CASE-MAC-001~010
- 목표: 최종 artifact에서 사람 필수 입력·동선·오류/정상 종료의 기존 CASE 결과가 유효하다.
- 개발 방향: 코드 변경 영향과 source/app identity를 대조해 필요한 실제 사람 CASE를 재확인한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0018, 0019

### 인수 기준과 검증
- [x] 0020-A: 사람 IME/hotkey/focus·안내·생산 동등 quit의 실제 증거. 영향 미확인·다른 app·자동화 대체는 NOT RUN. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.
- [x] 0020-B: 시작 시 이력이 참조하는 버전의 메타데이터 또는 본문 누락을 검출하고 복구 안내만 표시한다. 소유 합성 저장소에서 안내·정상 작업 창 차단·종료·기존 데이터 불변과 정상 프로필 재시작을 확인했다. 최종 재빌드의 source와 앱 digest는 안내를 실제 확인한 앱과 일치한다.

### 진행 문서
- [x] [task0020-0001.md](task0020-0001.md): 최종 앱 사람 인수

## 0021: 문서·증거·자원 최종 완료 감사
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: [plan.md](plan.md) Phase 5 / AC-05, CASE-MAC-010(최종)
- 목표: 모든 필수 기준과 증거·현행 문서가 일치하고 소유 자원·이전 산출물이 정리된다.
- 개발 방향: task별 실제 결과를 기능 지도/evidence에 연결하고 자원·링크·source index·safety/diff를 감사한다.
- 범위/제외: 해당 계약의 직접 소비자·검증·필요 문서만 변경. plan의 제외 범위·기존 원본/개인 데이터 보호 유지.
- 선행 태스크: 0015, 0016, 0017, 0018, 0019, 0020

### 인수 기준과 검증
- [x] 0021-A: AC-01~05·CASE-001~010 실제 PASS, 필수 NOT RUN/FAIL 0·정리 검증. 실제 개인/OS/타 프로젝트 무변경. 이후에만 Achieved. 입력·환경·행동·실패 판정은 연결 CASE/QUAL과 현재 진행 문서에 고정한다.

### 진행 문서
- [x] [task0021-0001.md](task0021-0001.md): 최종 증거와 자원 감사

## 0022: macOS release proc-macro 로딩 호환성
Status: Completed
- [x] 상세 태스크의 검증 가능한 목표 달성
- 계획 근거: Phase 1 / AC-01의 새 artifact 준비와 현재 빌드 회귀 우선 처리. 0002의 선행 blocker.
- 목표: 현재 macOS27.2/Rust1.94에서 build-time proc-macro가 정상 로드되어 기존 locked/offline arm64 release build가 성공한다.
- 개발 방향: 실제 dyld/LC_SYMTAB RED를 보존하고 workspace release build-override의 strip만 명시한다. runtime release 최적화·저장/도메인·SDK/OS는 변경하지 않는다.
- 범위/제외: Cargo.toml의 build dependency profile과 직접 build 검증만. 새 의존/lockfile·OS 설정·버전 업그레이드·전체 cache 삭제 제외.
- 선행 태스크: 0001

### 인수 기준과 검증
- [x] 0022-A: 원래 실패한 command actual exit0/13m39s, 새 macro loader2PASS·정렬0 및 lockfile unchanged. App packaging/사용자 인수 완료는 아님. 직접 증거는 진행 문서 참조.

### 진행 문서
- [x] [task0022-0001.md](task0022-0001.md): release build-time strip 호환성 RED→수정→실제 build
