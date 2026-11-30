# 같은 Mac 실사용 인수 명세

목적: 다음 계획의 한 사용자 여정을 실제로 재현할 입력·행동·관찰 결과와 판정을 소유한다. [단계별 계획](plan.md), [문서 계약](../domains/documents/contract.md), [첨부 계약](../domains/assets/contract.md), [탐색 계약](../domains/exploration/contract.md), [데이터 정책](../policies/data-lifecycle.md)을 적용한다.

## 실행 준비·actor·데이터

계획 작성일에는 모든 사례가 **NOT RUN**이었다. 2026-11-25 현재 CASE-MAC-001~009와 010 안내 부분을 확인했으며 READY-05의 동일 artifact 최종 검증이 진행 중이다. [현재 검증 기록](../release/evidence.md#현재-인수--ready-04-진행-중)에 직접 진행 문서·artifact와 남은 하위 항목을 연결한다. 과거 자동 통과를 새 사람 인수의 결과로 대체하지 않는다.

actor는 같은 Mac에서 실제 앱을 조작하는 개인 사용자/검증자다. 에이전트는 자동 계약·저장소 readback·증거를 준비한다. 사람의 한글 IME 조합과 전역 단축키가 필요한 사례는 실제 사람 입력 증거가 있어야 한다. 자동 DOM text 주입은 대체하지 않는다.

실행 전 기준 source와 unsigned arm64 app/DMG를 식별하고 macOS/arch·실제 실행 방법·입력기·단축키 충돌 여부를 기록한다. 기존 receipt와 현재 파일이 같은지 확인하지 않고 같은 artifact라 부르지 않는다. 개발 전용 fault flag나 smoke hook을 일반 사용 기본값으로 켜지 않는다.

기존 harness의 **격리된 synthetic workspace**를 사용한다. 실제 개인 workspace·원본 파일·기존 backup은 사용하지 않는다. profile isolation과 readback 수단이 없으면 먼저 READY-01에서 확보하고 dependent 사례를 시작하지 않는다. 환경은 bootstrap에서만 받으며 실행 중 env 변경을 요구하지 않는다.

하나의 기본 여정 fixture:

- 문서 A/B: 서로 다른 첫 줄 제목, 한글 조합·Unicode·줄바꿈·중간 삽입을 판별할 본문, A↔B 링크·백링크·태그.
- 별도 동일 제목 문서: 위키 추천 ambiguity 확인용. canonical identity는 증거에서 마스킹.
- asset S: current A/B와 current Canvas에서 공유. 보관 Canvas 참조도 확인한다. asset U: 삭제 시나리오용 미참조 원본. 허용 이미지·안전한 미지원 형식·원본 누락 조건은 synthetic 데이터로만 준비.
- Canvas C: 문서/asset/메모 node·edge·geometry·viewport. 생성·보관·재열기 후 참조/상태를 비교한다.
- version V1/V2와 backup B0: diff·preview·stale conflict·append-only 복원·기존 backup 보존 확인용.
- actual readback: exact Markdown digest·첫 줄 제목·current version·history 개수/내용 digest·association·current 참조 수·object/metadata/FTS 존재·Canvas revision/geometry·journal terminal. 사용자 원문/절대 경로/secret을 증거에 복사하지 않는다.

## 사례와 합격 기준

| ID / 목표·요구 | 전제·입력·행동 | 관찰 가능한 PASS | FAIL 또는 NOT RUN 조건 | 현재 |
| --- | --- | --- | --- | --- |
| CASE-MAC-001 / GOAL-04·REQ-01/14 | 식별된 앱과 owned profile로 최초 실행·기본 workspace 확인. 기존 사용자 데이터 무변경 점검 | 수동 env/외부 DB/Git/Node 요구 없이 초기화, 준비/오류 상태 구분. baseline identity·격리·readback 확보 | 출처 불명 app·개인 데이터 혼용·빈 성공은 FAIL. profile/도구 없으면 NOT RUN | PASS |
| CASE-MAC-002 / GOAL-01·REQ-02/12/26 | 실제 ⌥⌘N capture→Inbox→동일 문서 열기. 한글 composition·줄바꿈·undo/redo·첫 줄 변경·Cmd+S. source modal 적용/취소/Escape, code/callout/링크/지원 외 원문 재열기 | 입력이 한 번만 반영, 취소/미적용 draft가 current를 바꾸지 않음. canonical/제목/reopen 일치, unsupported data loss 없음. 추천 중 composition·keyboard/pointer 선택 한 번 적용 | 조합 중복/손실·취소 저장·raw HTML unsafe·hotkey 미도달은 FAIL. 실제 IME/hotkey 미입력은 NOT RUN | PASS |
| CASE-MAC-003 / GOAL-03/05·REQ-04/10/26 | A에 신규 첨부, B에 기존 S 연결, C와 보관 Canvas에 S 참조. preview/open·좁은 창 inspector·keyboard action. A 연결만 해제 | 원본 중복 없이 연결, preview가 panel을 넘지 않음. metadata/action 접근, 명시 open 실패/미지원 안내. S 원본·B/Canvas 참조 보존·reopen 일치 | 넘침/가려진 action·허위 open 성공·unlink가 shared 원본 삭제는 FAIL | PASS |
| CASE-MAC-004 / GOAL-02/05·REQ-03/09/10/11 | A/B 제목 변경 후 Search/links/backlinks/Global/Local/Home/Canvas/Assets/Backup 이동. Document 메뉴·root recent·중복 제목 추천·Canvas 선택/명시 open·Graph filter 확인 | 같은 current 문서/제목으로 이동, route별 recent 유지. Document 마지막 문서 재개. duplicate title 임의 연결 없음. 선택·hover만으로 저장/이동 없음. current counts/filter·태그 의미 일치 | stale/deleted 재노출·검색 자동 점프·ID/path label·임의 연결·보기 설정이 데이터 write하면 FAIL | PASS |
| CASE-MAC-005 / GOAL-03·REQ-05/06/07 | V1/V2 current↔version·version↔version. 동일/빈/중간 줄 삽입·삭제/첫 줄/긴 줄/한글 Unicode 자동 fixture와 사람 비교. preview 후 current 변경→stale 적용, 새 preview→정상 복원 | suffix 오인 diff 없음·결과 결정적. preview/stale는 no-write. 정상 복원은 target 내용의 새 version, 직전 version 불변. 제목/asset/projection/readback 일치·같은 operation 중복 없음 | overwrite·stale write·첨부/projection 불일치·단순 화면만 확인하면 FAIL/검증 부족 | PASS |
| CASE-MAC-006 / GOAL-02/03·REQ-04/06/08/13 | S 삭제 차단(문서 및 보관 Canvas 참조 각각). U/복원 fixture는 참조0 재확인 후 원본 삭제. B0 보존·새 backup, missing original restore. 별도 문서 current 삭제와 stale 요청 | D1 차단 no-write. 삭제 원본/metadata/FTS 부재, history/B0 불변, 새 backup에 삭제 bytes 없음. missing restore BlockedMissingAssets no-write. current 삭제 guard·fan-out·pointer·Inbox 정리, Graph 재노출 없음·history/공유원본 보존 | UI page만으로 참조 판정·원본/이력 동반 삭제·빈 첨부로 복원 성공·expected guard 무시는 FAIL | PASS |
| CASE-MAC-007 / GOAL-01/03/04·REQ-01/12/13/14 | 정상 저장 후 창 닫기→재열기, 명시 종료→같은 profile 재실행. capture shortcut lifecycle, 별도 owned profile로 B0 restore→다시 재시작 | 창 닫기는 기존 계약대로 숨김, 명시 종료와 구분. duplicate hook/capture/process 없음. 문서/version/title/assets·Canvas geometry·Inbox/recent·검색/Graph exact readback, backup source 불변 | session 생존만으로 PASS 불가. 즉시 process exit로 cleanup 검증 누락·저장 유실/중복이면 FAIL. 사람 입력 없으면 해당 부분 NOT RUN | PASS |
| CASE-MAC-008 / GOAL-03/04·REQ-04/06/08/14/25 | 기존 bounded fault harness로 첨부 등록/원본 삭제·restore current switch·current delete fan-out의 지원된 중단 지점 실행. 같은 operation 재시도→재시작. safe missing/unsupported/corrupt fixture 안내 | 부분 실패 typed 상태, current/selection 보존. orphan association/중복version 없음, journal 복구 terminal·원본/metadata/FTS/참조 exact 결과. 실패와 다음 행동을 사용자에게 이해 가능하게 안내 | 새 요청 반복으로 성공 위장·손상 원본 덮기·무제한 retry/timeout 확대는 FAIL. 해당 fault 수단 미확보는 NOT RUN | PASS |
| CASE-MAC-009 / GOAL-05·REQ-21/23 | 기존 opt-in local REST와 변경 영향이 있는 read/search/access/lifecycle 계약. synthetic credential 사용·default off·종료 확인 | 기존 loopback 범위·권한/응답 유지. 신규 endpoint/원격 공개 없음. 변경 영향 회귀와 package REST 결과·scope 기록 | 실제 Keychain 인증으로 확대 주장·listener 잔여/권한 우회는 FAIL. 이 CASE의 수동/자동 하위 결과 구분 | PASS |
| CASE-MAC-010 / GOAL-04·REQ-25/26 | READY-04에서 label/error/복구 행동·안내·keyboard/focus/narrow 검토. READY-05에서 같은 artifact 최종 증거·자원 감사 | 제목 바꾸기·첨부 해제/원본 삭제 차이·원문 fallback·복원 차단·창 숨김/종료가 설명과 일치. 내부 ID/경로/secret 비노출, owned child/fixture/staging 잔여 정리, 나머지 필수 사례의 실제 PASS 증거 확보 | 문서만 생성·known critical failure 미해결·필수 NOT RUN·증거 identity 불일치면 완료 불가. 안내/최종 감사 둘 다 통과해야 이 CASE 완료 | PASS ([최종 감사](../../.tasks/task0021-0001.md)) |

CASE-MAC-008은 이미 지원된 synthetic fault 경계를 먼저 사용한다. 새 fault 주입 기능이 꼭 필요하면 정확한 실패 가설·소유 자원·종료 조건과 제품 영향 없는 경계를 상세 task에 정의한다. 실제 macOS session/WindowServer 장애를 인위적으로 유발하지 않는다.

CASE-MAC-010 시작 복구 안내 추가 (2026-11-29 사용자 승인). 이력이 참조하는 저장 버전의 메타데이터 또는 본문 파일이 누락된 합성 저장소는 정상 작업 화면을 열기 전에 중단한다. 기존 문서·이력·스냅샷·백업을 삭제하거나 덮어쓰지 않고, 앱을 종료한 뒤 저장소를 보존하고 확인된 백업을 검토하도록 안내한다. 실제 앱의 안내와 종료, 시작 전후 원본 일치, 정상 저장소 재시작을 확인한다.

CASE-MAC-007의 workspace backup 복원은 사용자 승인에 따라 기존 복원 기록에 재생성 진행 상태를 추가한다. 기존 기록을 읽고 중단 시 원본을 보존하며 같은 작업을 복구·재개해야 한다. Search/Graph 재생성과 durable readback 전에 완료를 표시하면 FAIL이다.

## 도구와 검증 분리

[README 개발 명령](../../README.md#run)·[AGENTS](../../AGENTS.md)를 사용한다. 다음은 실행 후보이며 이번에는 실행하지 않았다.

- UI 생성/TS: `node scripts/build_desktop_assets.mjs`, `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/*.ts`. 실제 Chromium이 필요한 회귀는 없으면 NOT RUN/실패로 남긴다.
- Rust 계약: `cargo test --workspace --locked --offline`. 기존 ignored의 분류를 보존하고 required ignored/release-only는 해당 명령으로 별도 실행한다. MCP deferred를 활성화하지 않는다.
- 성능: [품질 목표](../architecture/quality-targets.md)와 task057~067의 직접 명령/fixture를 사용한다. debug timing·빈 결과·표본 누락은 대체 증거가 아니다. Cargo/GUI/성능을 동시에 실행하지 않는다.
- 재빌드 필요 시 `node scripts/build_unsigned_macos_release.mjs --receipt-file <새 receipt>`. 같은 app 재사용 검증은 `node scripts/probe_unsigned_macos_package.mjs --receipt <절대 JSON> --app <절대 app> --dmg <절대 dmg>`. 기존 fresh-build REST wrapper를 재사용 probe라고 부르지 않는다.
- 실제 사람 조작·focus/IME 관찰, native adapter의 durable readback·synthetic digest/참조/journal 검사. 화면만으로 no-write나 영속성을 추정하지 않는다.

기존 probe의 hard timeout·output bound·자기 child 종료·finally cleanup을 유지한다. 단축키와 창/종료 확인에서는 production-equivalent lifecycle을 사용한다. smoke의 즉시 종료 경로로 정상 종료·hook 정리가 증명됐다고 기록하지 않는다.

## 결과 양식과 진행 조건

CASE별로 다음 항목을 실제 실행 후 기록한다.

```text
case_id / 하위 검증(자동 또는 사람)
실행 시각·host/arch·입력기·실행 방식
source fingerprint / app·DMG receipt / owned fixture 식별
입력·전제 / 실행 행동 / 관찰한 결과와 durable readback
PASS | FAIL | NOT RUN / 안정 오류 code / 증거 링크
필수 여부 / 실패 수정 task / 재검증 범위 / 정리 결과
```

계획 작성 시 baseline은 CASE-MAC-001~010 모두 NOT RUN이었다. 현재 실행 판정은 위 요약·사례 표와 검증 기록을 따른다. “환경 없음”은 PASS가 아니다. 필수 하위 항목의 FAIL/NOT RUN을 평균 점수나 전체 테스트 수로 가리지 않는다. session 종료/잠금으로 중단되면 interrupted/NOT RUN과 관찰 사실을 남기고 원인 진단 전 자동 반복 실행하지 않는다.

수정 뒤 해당 CASE와 영향 회귀를 통과하고, 최종 같은 artifact에서 필요한 package/restart·성능·사람 확인을 묶는다. 결과는 [검증 기록](../release/evidence.md)과 기능 지도에 반영한다. 이 결과가 있어도 다른 컴퓨터·production Keychain·서명·공개 RC·host 안정성을 인증하지 않는다.
