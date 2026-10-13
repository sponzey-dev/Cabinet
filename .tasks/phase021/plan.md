# 개인 로컬 첨부 원본 삭제 기능 계획
Status: Planned

## 1. Goal and Scope

기존 Assets에 명시적 **현재 workspace 첨부 원본 영구 삭제**를 추가한다. unlink·metadata 제거와 별도 usecase로 참조 guard·확인·object/catalog/Search 반영·재시작 복구를 완성한다. 이미 내보낸 backup이나 다른 위치의 복사본은 변경하지 않는다.

- 범위: macOS 개인 로컬 앱, 기존 Assets 화면의 명시적 작업, Domain/UseCase/Port/Adapter/Tauri 연결, 파일·metadata·current document/Canvas 참조, Search projection, restart recovery와 same-Mac synthetic package 검증.
- 목표 사용자 결과: 사용자가 참조 상태와 삭제 결과를 이해한 뒤 미사용 첨부 원본만 명시적으로 지울 수 있고, 삭제 실패·경합·재시작에도 문서·다른 첨부를 손상하지 않는다.
- 제외: MCP, 신규 REST route, 네트워크/server, 다른 컴퓨터·플랫폼, OCR/WebDAV/ZIP, UI 재설계, 실사용 데이터·Keychain, 서명/notarization/최종 RC 승인.
- 2026-10-06 D1을 승인했다. Phase 1 계약 gate를 닫아 구현을 시작했으며, 정책 승인은 release 인증을 뜻하지 않는다.

## 2. Current Plan Assessment

- Archive and create로 활성 기록 24개를 `phase020/`에 보관하고 `phase001`~`phase019`는 유지했다. 직전 계획 완료는 이번 목표로 승계하지 않았다.
- 경계: unlink와 metadata/Search tombstone은 별도 usecase이며, `LocalAssetStore`의 bytes 삭제 primitive는 아직 product command에 연결되지 않았다. 범위는 PROJECT REQ-04다.
- D1: current Document/Canvas refs가 0일 때 허용, history 불변 및 missing-byte restore `BlockedMissingAssets`, 미래 backup에서 bytes 제외, 기존 export 불변.
- Authority: Document refs는 revision에서 association projection으로 나오고 document OS lock은 per-document다. Canvas current record는 archived target을 유지하고 CAS만 쓴다. Backup staging은 공유 lock 없이 여러 store tree를 복사하므로 complete read와 common workspace claim이 필요하다.
- task001~009 evidence: backup/export·Canvas/archive 보존, domain eligibility, typed current reader, read-only preview, reservation/claim contracts, exact-stage checkpoint와 Search identity readback을 테스트했다. 제품 command/UI와 local reader/claim adapter는 남아 있다.
- UI와 destructive command는 미구현이다. UI는 기존 Assets의 명시 확인만 사용한다.

## 3. Architecture and Boundaries

Domain은 삭제 guard/result, UseCase는 reference·metadata·object·operation ports를 소유한다. Adapter는 durable journal·local object store·reference authority를 조정하고 Tauri는 DTO/command/Assets action을 연결한다. core에는 raw filesystem과 UI state를 두지 않는다.

## 4. Cross-Cutting Rules

- **C1 Architecture/config/I/O:** Layered/Clean 경계·DI·명시 DTO; 외부 I/O는 port/adapter에서만 한다. 새 설정은 추가하지 않으며, 불가피한 설정은 bootstrap에서 1회 검증·주입한다. common core는 macOS/React/Tauri 타입을 모른다.
- **C2 TDD/Tidy:** 동작 실패 테스트→최소 구현→정리→회귀. 별도 동작 없는 정리는 기능 커밋과 분리한다.
- **C3 State machine/destructive lifecycle:** stale revision·참조 있음·불명확한 조회는 no-write fail-closed. 첫 destructive write 전에 durable reservation을 만들고 완료 전 신규 reference·inconsistent backup을 막는다. Search worker/rebuild는 동일 claim으로 삭제와 직렬화한다. Recovery journal은 exact interrupted stage를 보존한다.
- **C4 Authority/privacy/logging:** Document current catalog, Canvas current revision, 보존 version과 asset object authority를 서로 대체하지 않는다. 본문·bytes·원본 경로·내부 ID는 UI/log에 노출하지 않는다. Product/Field Debug/Development log를 분리하고 이 계획은 최소 Product event/error만 쓴다.
- **C5 Performance:** 기존 사용자 조회 p95 300ms 목표를 유지한다. 측정 데이터·host·warm-up·sample과 source identity를 남기며 새 수치 목표를 만들지 않는다.
- **C6 Source docs:** 변경된 의미 있는 source/test 경계의 `source.md`와 계약 주석을 동기화하고 path/link/누락/중복을 확인한다.
- **C7 Scope:** macOS 현재 앱의 synthetic profile만 인증한다. MCP·타 컴퓨터·유예 플랫폼·사용자 데이터/Keychain·최종 RC gate는 포함하지 않는다.

## 5. Implementation Phases

각 phase는 이전 phase의 결정·검증이 반영된 1~2개 기능 경계만 소유한다. 구현 변경 시 해당 source index와 `PROJECT.md` 상태를 같은 phase에서 갱신한다.

### Phase 1 — 삭제 계약과 참조 authority 확정

Status: Complete — D1, authority, query-error and retry contracts fixed

- 범위: Document association, archived/current Canvas target, restore preflight와 backup/export semantics를 source/test로 확인한다. complete reader는 모든 current source를 읽고 projection-not-ready/limit/conflict/storage/corruption/schema 상태에서 fail-closed 한다. Shared workspace claim은 Document attachment/import/restore, Canvas current-record mutation, backup snapshot과 deletion을 같은 mutation 경계로 정렬한다.
- 실패/재시도 계약: stale/active-reference/incomplete-read/claim conflict는 destructive write 전 no-write다. 첫 write 전 durable reservation을 기록하고 resolve 전 신규 reference·inconsistent backup을 막는다. Partial mutation은 exact stage `RecoveryRequired`; 같은 operation/stage만 재시도한다. `Completed`는 object, metadata, Search readback 및 reservation 정리 이후다. 기존 export 불변, history 보존, missing-byte restore `BlockedMissingAssets` no-write.
- 완료: D1, authority, complete-query/error, participating operations, retry/error 계약이 PROJECT REQ-04 및 source/test evidence와 일치한다. fake-port deletion no-write는 Phase 2, process/mutation interleavings는 Phase 3에서 검증한다. C1, C3–C7.

### Phase 2 — 독립 삭제 usecase와 명시적 runtime 명령

Status: In progress — preview, lifecycle, journal/claim/Search-readback contracts implemented; deletion command remains

- 범위: metadata-only removal과 구분된 preview/command, expected asset version, stable operation identity, reference guard와 typed state/error를 UseCase/Port에 연결한다. Lifecycle은 `Validating → Reserving → DeletingObject → RemovingMetadata → ReconcilingSearch → Verifying → Finalizing → Completed`이며 `BlockedReferenced/Conflict/Failed/RecoveryRequired`를 구분한다.
- 검증: Phase 1 no-write/error matrix를 fake-port tests로 먼저 고정한다. stale revision·Document/Canvas 참조·불완전 reference query·claim conflict·중복 요청은 원본, metadata, associations, search state를 쓰지 않는다. 실패 뒤 같은 operation 재실행은 한 번만 완료되고 안정적인 error code를 반환한다.
- 완료: 모든 진입점이 같은 usecase/port 계약을 사용하고 unlink/archive/metadata removal이 원본 삭제로 동작하지 않는다. 영향 usecase/adapter/Tauri tests 및 source docs가 통과한다. C1–C4, C6.

### Phase 3 — 로컬 저장·경합·복구 통합

Status: Not started — Phase 2 gate

- 범위: durable journal/reservation과 common workspace mutation claim을 둔다. Document attachment/import/link/unlink/restore, Canvas create/revise/archive, asset Search worker/rebuild, backup snapshot과 deletion을 claim 아래 정렬한다. Pending reservation은 신규 참조·backup을 막는다. Bytes/metadata/Search order와 startup recovery를 구현한다.
- 검증: object 삭제 전·후 metadata failure, journal/queue failure, process exit, retry, attach/Canvas mutation/backup 경합을 deterministic failure injection과 별도-process readback으로 확인한다. 삭제 대상 원본만 사라지고 unrelated/shared 원본, current 문서, Canvas revision, history가 보존되는지 확인한다.
- 완료: 성공은 original·catalog·Search durable readback 이후에만 반환한다. 불확실한 부분 완료는 `RecoveryRequired`이고 retry가 멱등이며 참조 생성과 삭제가 동시에 성공하지 않는다. C1–C6.

### Phase 4 — 기존 Assets 작업과 같은-Mac 기능 인증

Status: Not started — Phase 3 gate

- 범위: 기존 Assets 진입점에 대상·참조 결과·영구 삭제 결과와 명시적 사용자 확인을 연결한다. 활성 참조/경합/stale 상태에서는 안전하게 막고, UI 재설계는 하지 않는다. 합성 격리 profile에만 same-Mac packaged flow를 추가한다.
- 검증: Desktop/React·Tauri integration tests에서 confirm/cancel, exact target, privacy-safe presentation, stale/retry를 확인한다. Fresh same-Mac package에서 unreferenced target 삭제→restart→not found/Search 제거를 확인하고, unrelated data·history·Canvas 보존 및 D1에 따른 historical restore 동작을 검증한다.
- 완료: 사용자가 기존 Assets 흐름에서 실수 없이 결과를 확인할 수 있고 command/store/projection이 재시작 후 수렴한다. `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md` 상태가 같고 실제 새 receipt가 있을 때만 `MVP_RELEASE.md`를 추가한다. C1–C7.

## 6. Risks and Decisions

| 위험/결정 | 통제 |
| --- | --- |
| 보존 version이 삭제 자산을 참조 | 승인된 D1: 과거 version은 불변으로 보존하고 restore는 `BlockedMissingAssets` no-write로 차단; 무단으로 과거 version을 다시 쓰지 않음 |
| 참조 조회와 삭제 사이 race | 공통 mutation claim 아래 recheck; 불완전 조회·stale revision이면 no-write |
| object/metadata/search 부분 실패 | durable operation identity/journal, explicit `RecoveryRequired`, retry 뒤 durable readback |
| backup/attach/Canvas 동시 실행 | 동일 asset mutation ownership 아래 순서화하고 interleaving tests 실행 |
| 사용자 혼동·오삭제 또는 export copy 오해 | 기존 unlink와 분리된 명시 “workspace 원본 영구 삭제” confirmation; current refs·restore 영향·기존 export copy는 유지됨을 설명; 내부 ID/path 미노출 |

## 7. Definition of Done

- 승인된 D1의 허용/차단 기준이 source contract와 테스트에 일치한다.
- 미사용 대상만 preview-confirm-command 경로로 지워지고 참조 있음/stale/race/error는 canonical data write 없이 거부된다.
- 성공 뒤 object bytes·metadata·Search가 사라지며 unrelated document/history/asset/Canvas data는 보존된다.
- 중간 종료 및 재시작 뒤 command 결과가 멱등하게 복구되고 false success/고아 상태가 없다.
- D1에 맞는 restore/backup 결과, error/log privacy, same-Mac packaged behavior가 검증된다.
- plan과 주요 문서의 scope·완료/남음 표기가 서로 일치하고 plan≤12,000자·200줄을 만족한다.

## 8. Next Actions

1. Phase 2에서 deletion preview/command를 fake ports로 구현하고 불확실한 상태가 write 없이 닫히는지 검증한다.
2. Phase 3에서 공통 mutation claim, durable recovery와 real adapter interleavings를 구현한다.
3. 이 계획은 기능 개발 계획이며 D1 정책 승인 외에 release 인증 또는 commit을 수행하지 않았다.
