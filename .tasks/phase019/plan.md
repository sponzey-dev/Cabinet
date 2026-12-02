# macOS 개인 로컬 기능 완결 계획
Status: Active

## 1. Goal and Scope

macOS 개인용 로컬 앱의 남은 데이터 수명주기 기능을 검증하고, 결함이 확인된 부분만 고쳐 최초 실행부터 capture·백업·복원·재시작까지 데이터가 보존되게 한다. 기능 상태와 다음 우선순위는 주요 문서에서 같은 근거와 범위로 설명한다.

- 포함: REQ-12 Quick Capture/Inbox의 현재 소스 재검증, REQ-14 초기화·migration·손상/미지원 입력 처리, REQ-13 workspace backup/restore와 데이터 소유권, 기존 REQ-21 read/search의 통합 readback, 변경 후 동일 macOS 호스트의 로컬 앱 패키지 smoke.
- 구현 범위: 사용자 문서·첨부·Graph·Canvas·search의 기존 개인 로컬 계약. 정상/실패/재시작/재시도 경로를 격리 synthetic profile에서 확인한다.
- 제외: MCP, 신규 API·listener, shared/server·multi-user·SaaS, 타 플랫폼, 신규 import/export 포맷, UI 재설계, 타 컴퓨터/clean-machine·사람 GUI 인증, 서명·공개 RC 승인.
- 실제 workspace·실제 Keychain secret은 검증에 사용하지 않는다. 기능 완료는 설치 승인이나 최종 RC 완료를 뜻하지 않는다.

## 2. Current Plan Assessment

- 처리 모드: 사용자가 선택한 보관 후 새 계획. 기존 활성 기록 30개를 `.tasks/phase018/`로 이동 보관했고 `.tasks/phase001/`~`.tasks/phase017/`은 유지했다. 보관 기록은 근거 이력이지 이 계획의 완료 표식이 아니다.
- 승계 근거: 직전 계획은 REQ-02~11/21을 focused current-source 근거로 완료했다고 기록한다. 구체적인 수치와 실행 조건은 `.tasks/phase018/plan.md` 및 당시 task에 귀속되며 새 계획에서 재주장하지 않는다.
- 현재 기능 증거: Quick Capture/Inbox usecase 22개, adapter 31개, Tauri 통합 15개 테스트가 통과했다. 테스트는 synthetic profile이다. capture 관련 최신 TypeScript surface 계약과 현재 source를 대상으로 한 패키지 receipt는 아직 확인되지 않았다.
- 정합성 문제: 보관된 `.tasks/phase018/task027.md`는 미실행, `state.md`/`context.md`는 Phase 7로 표시됐지만 PROJECT/README는 Quick Capture 패키지 흐름 완료를 적고 있다. receipt는 기록된 artifact fingerprint에만 유효하다. Phase 1에서 source·테스트·receipt별 주장을 분리해 현재 상태를 확정한다.
- 미해결 결정: 기존에 명시 지원된 backup/schema 입력 목록을 넘는 호환성 추가는 범위 밖이다. 새로 불명확한 호환성·데이터 변환 계약이 발견되면 구현 전에 decision gate로 멈춘다.

## 3. Architecture and Boundaries

- Domain/usecase는 platform-neutral 계약과 규칙만 소유한다. 파일·SQLite·OS 경로, 앱 bootstrap과 Tauri 명령은 adapter/platform 경계에 둔다.
- 현재 Markdown/version, asset 원본, association, Canvas·Graph 관계, 검색 projection의 authority를 구분한다. backup은 지원 범위의 authoritative data를 담고, rebuildable projection은 계약된 재생성 절차를 사용한다.
- migration/restore의 검증·적용을 분리한다. 실패·충돌·손상·미지원 입력은 명시 오류와 복구 가능 상태를 반환하고 검증된 기존 workspace를 부분 덮어쓰지 않는다.
- macOS 경로·파일 선택·앱 조립 차이는 adapter에 한정하고 공통 usecase/domain을 macOS 전용으로 만들지 않는다.

## 4. Cross-Cutting Rules

- **C1 TDD/Tidy First:** 실패 테스트→최소 구현→정리 순서. 구조 정리는 동작 변경과 분리한다.
- **C2 계층/계약:** 외부 I/O는 port/adapter 경계에서만 수행하고 유스케이스는 입력·결과 DTO와 명시적 의존성을 사용한다.
- **C3 내구성:** 다단계 흐름은 상태·guard·오류·재시도·terminal 상태를 명시한다. 동일 operation 재시도는 중복 생성 없이 수렴해야 한다.
- **C4 안전한 검증:** 합성 데이터와 격리 profile을 사용한다. secret, 본문 원문, 절대 경로를 로그·receipt에 기록하지 않는다.
- **C5 설정/로그:** 설정은 bootstrap에서 1회 검증해 주입한다. Product/Field Debug/Development Log의 목적과 redaction 규칙을 지킨다.
- **C6 성능:** 사용자-facing 조회 목표 p95 300ms, 기존 REQ-11 검색 150ms 및 freshness 1s 목표를 측정 조건·데이터 크기와 함께 기록한다. 이 계획에서 새 SLO를 만들지 않는다.
- **C7 소스 문서화:** 책임/경계가 바뀐 source/test 디렉터리의 `source.md`와 조건부 contract 문서를 같은 변경으로 동기화하고 경로·링크·계약을 검사한다.
- **C8 기준 문서 소유권:** `PROJECT.md`는 요구 상태, `MVP_RELEASE.md`는 artifact receipt, `README.md`는 실행·현재 상태, `ROADMAP.md`는 장기 단계, `SCHEDULE.md`는 승인된 우선순위를 소유한다. 같은 상태를 서로 다르게 주장하지 않는다.

## 5. Implementation Phases

각 phase는 관찰된 공백만 수정한다. 기능 변경이 없으면 그 사실과 재현 가능한 검증을 기록하고 다음으로 간다.

### Phase 1 — Quick Capture/Inbox 기준선 확정 (REQ-12)

Status: Complete — 2026-10-01 current-source synthetic evidence: capture/Inbox usecase 22/22, adapter 31/31, Tauri runtime 15/15 (Inbox 4 + Quick Capture 11), TypeScript surface 4/4 passed. Coverage includes idempotent Inbox completion, same-ID/body Home/Search readback after runtime restart, failed projection handoff recovery with one recent entry and exactly three durable projection works, and the existing ≤300ms capture-success assertion. No new app/DMG receipt; same-source package verification remains Phase 4.

- 범위: current-source capture 저장/실패·draft recovery, Inbox pending→completed, 재시작 뒤 Home recent와 Search가 같은 canonical document를 읽는 계약.
- 검증: capture/inbox usecase·adapter·Tauri 통합 suite와 관련 TypeScript surface contracts. stale state 기록과 latest receipt의 source identity를 대조한다.
- 완료: 정상·실패/같은 operation retry·runtime 재구성 뒤 Inbox, Home, Search, 본문이 동일 identity로 수렴하고 current-source 증거 및 요구 상태가 기록된다. package 재빌드는 Phase 4에서 한다. C1–C5, C7–C8.

### Phase 2 — 첫 실행과 schema migration (REQ-14)

Status: Complete — 2026-10-01 current-source synthetic tests: adapter 27/27 and Tauri migration/upgrade 10/10 passed. Verified clean initialization and legacy migration/readback in separate OS processes; corrupt, conflicting, partial, nested/dangling symlink, and future-marker cases fail closed or resume idempotently. Package receipt remains Phase 4.

- 범위: 빈 격리 profile 자동 초기화, 현재 명시 지원하는 legacy schema 승격, corrupt/future/unsupported 입력의 fail-closed 및 recovery 경계.
- 검증: fresh profile과 각 지원 schema에서 별도 process 재시작 readback; 손상/미지원 주입 시 원본·기존 current/history/asset을 보존하는지 검증한다.
- 완료: 기본 workspace가 수동 설정 없이 생성되고 지원 입력은 결정적으로 승격되며 거부 입력은 데이터를 부분 변경하지 않는다. C1–C7.

### Phase 3 — workspace backup/restore 및 데이터 보존 (REQ-13)

Status: Complete — 2026-10-01 current-source synthetic evidence: domain manifest 7/7, adapter package/restore 27/27, backup usecase 34/34 and Tauri runtime/restart 13/13 passed. Schema 1/2 compatibility and future schema 3 rejection are confirmed; cancel/tampered package preserve exact live data; interrupted restore rollback/recovery is idempotent; current/history/assets/shared associations/Canvas/Graph and post-restore Search readback pass, including a separate-process relaunch smoke. No new app/DMG receipt; Phase 4 remains.

- 범위: 현재 지원 backup package의 manifest/입력 검증, document current/history, asset bytes·association, Canvas와 파생 Graph/search 재생성·readback.
- 검증: 같은 synthetic profile에서 생성→restore→별도 process 재시작. 취소·손상·중간 실패·재시도에서 기존 workspace 보존 및 중복 없는 복구를 확인한다. 기존 backup/recovery 및 migration E2E를 재사용한다.
- 완료: 지원 package는 소유 데이터와 관계를 복구하고 실패 package는 기존 workspace를 변경하지 않는다. 원본과 projection authority가 혼동되지 않는다. C1–C7.

### Phase 4 — 로컬 수직 회귀와 문서 종결

- 범위: 최초 실행→문서/첨부/Graph·Canvas/search→Quick Capture/Inbox→backup/restore→재시작 readback을 기존 macOS 개인 로컬 기능으로 검증. 신규 기능이나 UI 재설계는 포함하지 않는다.
- 검증: 바뀐 source의 관련 JS/Rust suites, 측정된 성능 gate, 새 unsigned app/DMG receipt와 같은 receipt를 지정한 local package probe(initial/restart/preservation/REST). MCP aggregate, Keychain 실계정, 타 컴퓨터, 사람 GUI는 실행하지 않는다.
- 완료: 합성 흐름이 같은 current data/association을 별도 process에서 읽고, package probe와 fingerprint가 일치하며, PROJECT·README·ROADMAP·SCHEDULE·MVP_RELEASE의 역할별 상태가 서로 모순되지 않는다. C1–C8.

## 6. Risks and Decisions

| 위험/결정 | 통제 |
| --- | --- |
| 루트 task/state와 주요 문서의 상태 불일치 | Phase 1에서 현재 source/test/receipt를 별도 근거로 분류; archive 완료 표식을 새 계획에 복사하지 않음 |
| migration/restore 실패로 기존 데이터 훼손 | 격리 profile, failure injection, pre/post durable readback; 미지원 입력과 symlinked legacy roots는 fail-closed |
| package receipt를 최신 source 증거로 오인 | Phase 4에서 새 receipt와 동일 receipt probe만 최신 package 근거로 기록 |
| 지원 범위 밖 형식·다른 플랫폼 요구 발견 | 명시 승인 전 추가하지 않고 decision gate에 격리 |

## 7. Definition of Done

- REQ-12/13/14의 성공·실패·재시도·재시작 계약이 현재 source에서 검증되고 결함만 수정된다.
- 기존 workspace를 보존해야 하는 실패 경로에서 current/history/asset bytes와 관계가 변경되지 않는다.
- source index와 조건부 contract docs가 변경된 경계와 일치한다.
- 같은 source/app/DMG identity의 로컬 package evidence와 각 측정 조건이 `MVP_RELEASE.md`에 귀속된다.
- 주요 문서가 개인용 macOS local scope, 현재 요구 상태와 다음 단계를 같은 기준으로 설명한다.
- 완료 선언은 기능 및 로컬 자동 smoke에만 한정한다. 최종 RC, clean-machine, 사람 GUI, 다른 컴퓨터, MCP 및 유예 플랫폼 완료를 뜻하지 않는다.

## 8. Next Actions

1. Phase 4에서 최초 실행부터 capture/Inbox·문서/첨부·Canvas/Graph/Search·backup/restore·재시작까지 통합하고, 같은 macOS 호스트의 현재-source app/DMG receipt와 동일 receipt probe를 검증한다.
2. 문서 역할별 상태를 마지막으로 조정하고, 새 artifact receipt가 만들어질 때만 MVP_RELEASE를 갱신한다.
