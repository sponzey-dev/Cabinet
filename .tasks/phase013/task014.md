# 작업 014: 복원 실패 보상·동일 문서 mutation 경계
Status: Completed

## 목표와 범위
- [x] Phase 5A/F7: 복원 primary commit 뒤 current projection 실패를 재현하고 이전 pointer·public current 본문/제목·history·operation journal을 함께 판정한다.
- [x] 실패 시 성공 오표시 없이 `RecoveryRequired`를 남기고 동일 operation 재시도에서 중복 append·다른 작업 rollback이 없도록 보완한다. 복원 보상과 concurrent update의 첨부 association rollback race도 차단한다.
- 제외: 전체 저장 모델 교체, 이전 version 삭제, 성공 계약 완화, Phase 5B package 인증.

## 방법 선택
- 현재 순간: candidate-to-previous compensation과 attachment restore 사이의 data-loss race를 exit 101로 재현했다. App-data-root/workspace/document-scoped OS mutation guard를 create/update/attachment mutate/restore/startup recovery 및 desktop authoring/mutation/attachment composition에 연결해 commit·projection·compensation·authoritative handoff를 직렬화했다. Related focused adapter/Desktop tests, actual desktop sink crash boundaries, and independent-runtime create/update readback are GREEN; execution records were stale before this task.
- 대상 언어·실행 단위: Rust usecase/port 계약과 local adapter/runtime, 임시 저장소·fake boundary tests.
- 지배적 위험: stale restore compensation가 newer current의 attachment association을 되감는 것, lock을 잘못된 workspace/document/root에 재사용하는 것, derived-event handoff나 terminal 기록 경계에서 current/history가 어긋나는 것이었다.
- 선택한 방법론·패턴: TDD로 race를 재현하고 same-document OS guard를 모든 current mutation/recovery boundary에 연결했다. Guard는 lock root와 workspace/document identity를 검증하며 Rust drop/process exit로 해제된다. Operation-bound preimage·version marker와 fail-closed recovery를 유지한다.
- 검증 근거·종료 기준: root-scope hardening 뒤 관련 adapter integration 30개(5 suites)+lock unit 1개, Tauri lib 23개, desktop authoring integration 18개가 통과했다. 실제 sink 이후 preterminal exit 77/postterminal-response exit 78 재시작 경계, same-operation replay 및 별도 runtime create/update current/history readback이 통과했다. Full adapter aggregate exit 0은 lock 통합 직후의 과거 근거로 구분하고 workspace 전체 gate는 task015 이후에서 수행한다.

## 검증
- [x] RED: projection 실패 시 `(pointer 보존, public 본문, public 제목, 미완료 journal) = (false,true,true,false)` 재현; 집중 test exit 101.
- [x] RED: 기존 startup 회귀의 실패 attempt 자동 승격 기대를 제품 계약으로 수정; 실패 직후 이전 pointer 기대에서 집중 test exit 101.
- [x] 중간 계약: port journal 9개·local journal 15개·restore usecase 4개, runtime 5개·startup 7개 통과. 정상 실패와 claimed/prepared·pending 재시작 복구를 구분해 검증했다.
- [x] RED: 부분 document write 뒤 재시작 recovery가 이전 pointer 단언에서 실패(`local_restore_projection_recovery_runtime_tests.rs:210`).
- [x] GREEN(해당 경로): 이전 current 보존·RecoveryRequired journal·동일 operation 재시도, partial document/known attachment 및 claimed/prepared·pending startup 복구 통과.
- [x] RED→GREEN: legacy unknown sidecar의 부분 첨부 write 재시작에서 preimage 부재로 실패를 재현하고, durable operation-bound preimage·반복 재시작·같은 operation 재시도 및 손상/identity 거부를 통과시켰다.
- [x] RED→GREEN: desktop 파생 work 전달 실패가 새 current/terminal journal을 남기는 결함과 retry identity marker 결함을 재현했다. terminal 전 Home/catalog/fan-out/work 전달, 이전 current·marker 보상, startup 이전 제목 재전달과 같은 operation 재시도가 통과했다.
- [x] BASELINE (제한 보상 수정 전): `cargo test -p cabinet-adapters --locked --offline -q`가 exit 101로 끝났다. `local_restore_document_revision_runtime_tests` 5개 중 2개가 pointer가 복원 전 version으로 되돌아오지 않아 실패했고 나머지 3개는 통과했다.
- [x] RED: `projection_failure_logs_primary_commit_before_recovery_required` 및 `document_projection_failure_restores_prior_attachment_associations`가 corrupt identity 경로의 복구 실패에도 이전 public current/attachments는 남아 있지만 pointer가 candidate에 머무르는 것을 재현했다.
- [x] GREEN: projection identity가 unavailable이고 exact previous public document가 남은 경우에만 exact candidate→previous pointer CAS를 허용했다. journal은 `RecoveryRequired`로 남으며 history를 삭제하지 않고 두 failing assertions 및 restore runtime suite 5/5를 통과했다.
- [x] Regression guard: storage failure를 전부 fallback 처리한 중간 수정은 path-reference corruption 기반 startup 복구 4개 assertion을 깨뜨렸다. fallback을 projection identity 자체의 unavailable 오류로 좁힌 뒤 restore runtime 5/5와 startup recovery 8/8 통과.
- [x] GREEN aggregate: `cargo test -p cabinet-adapters --locked --offline -q`가 최종 제한 수정 뒤 exit 0으로 끝났다.
- [x] CRASH_BOUNDARY: `interruption_after_handoff_restarts_nonterminal_and_reuses_restore_version`의 child process가 handoff callback 성공 뒤 `Committed` journal 기록 전 exit 77로 종료됐다. 부모는 `RecoveryRequired`·candidate pointer를 읽고 startup이 previous current로 보상하는지, 같은 operation retry가 같은 version을 재사용하고 journal만 terminalize하는지 확인했다; targeted test 1/1 PASS.
- [x] RED: `local_restore_document_revision_runtime::tests::failed_restore_compensation_does_not_rewind_concurrent_update_attachments`가 exit 101. restore가 candidate pointer를 확인한 직후 update가 newer pointer/body를 commit; restore compensation이 그 newer current의 attachment association을 되감아 `[]`가 기대 association `[asset]` 대신 남는 것을 재현했다.
- [x] GREEN: root-scoped same-document mutation/recovery guard로 compensation race를 차단했다. Desktop sink의 terminal 전·후 process crash/restart와 별도 runtime create/update를 추가 검증했다.
- [x] REFACTOR: 추가 정리 불필요 — lock contract는 adapter 경계에 분리되어 있고 composition에서 주입되며, Tidy First와 맞지 않는 별도 구조 변경은 확인되지 않았다.
- [x] DOCS: `crates/cabinet-adapters/src/source.md`, `apps/desktop/src-tauri/source.md`, `apps/desktop/src-tauri/src/source.md`, `PROJECT.md` REQ-06, `MVP_RELEASE.md` Current Release Evidence 및 `.tasks/plan.md`를 집중 GREEN/잔여 통합 gate와 일치시켰다. task/state/context의 stale RED도 본 변경에서 동기화했다.
- [x] REVIEW: guard가 root/workspace/document identity를 검증하고 commit→projection→compensation→handoff 전 구간을 보호함을 source에서 확인했다. Lock unit은 independent runtime exclusion, scope mismatch, guard drop 후 재획득을 검증한다. 사용자 본문/asset bytes는 journal/preimage/lock file에 추가하지 않는다. Workspace aggregate와 package/GUI gates는 범위 밖 잔여 항목으로 유지한다.

## 결과
- 변경: journal 완료를 projection/readback 뒤로 미루고, restore runtime의 실패 보상·동일 operation 재시도와 startup claimed/prepared·pending 복구를 구현했다.
- 테스트: race regression은 guard 연결 전 exit 101로 재현 후 GREEN. Root-scoped hardening 후 관련 adapter integration 30/30(5 suites)+lock unit 1/1, Tauri lib 23/23, `document_authoring_runtime_tests` 18/18 PASS. Actual `DesktopDocumentChangeSink` child-process exit 77/78 경계에서 restart·same-operation retry와 history 중복 방지 통과; 별도 runtime create→update current/history readback 통과. Full adapter aggregate exit 0은 root hardening 전, workspace Rust aggregate는 미실행.
- 문서: adapter/Tauri source indexes, PROJECT REQ-06, MVP_RELEASE release evidence, plan, task/state/context의 현재 상태를 동기화했다.
- 위험/다음: Phase 5A 집중 구현은 완료. Phase 5B의 전체 TypeScript/workspace Rust 회귀, 성능/security·fresh package 및 동일 receipt probe가 남아 있다. Packaged UI/WebView는 usable GUI session에서, clean-machine 설치 승인은 별도 Mac/VM 확보 후에만 검증한다. DOC-09 내부 Git-engine의 RC 범위는 미결정이다.
