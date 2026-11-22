# 작업 049: 원본 삭제 후 문서 복원·백업 D1 인수
Status: Completed

## 목표
- [x] Phase2/A2/D1: 실제 원본 삭제 뒤 과거 문서의 첨부 복원은 BlockedMissingAssets로 no-write이며 이후 workspace backup에 삭제 bytes가 포함되지 않는다.
- 인수 기준: synthetic 실제 authoring/history/asset/catalog/search/backup에서 첨부가 있던 과거 version을 보존하고 current 연결을 해제한 뒤 삭제한다. Restore preview/command는 missing asset 차단, current/history/association은 unchanged다. 새 backup은 삭제 원본을 제외하고 이전 export/다른 asset은 byte-stable하다. Reopen 후 결과가 유지된다.

## 범위
- 기존 authoritative authoring restore/preflight·current association·backup package 포트/runtime와 task046~048 삭제를 사용한다. 예상 파일: 실제 Native original/restore/backup 인수 tests, 실패가 가리키는 직접 소유 모듈/mapper와 source index.
- 구현 전 기존 restore/backup 확장 지점·경로·예외 계약을 확인하고 이미 통과하는 계약을 다시 개발하지 않는다. 기존 실패를 발견하면 해당 source/입력/실제 RED를 기록하고 최소 보완한다.
- 제외: 삭제 정책/새 API/UI 활성화·타 컴퓨터·실사용 데이터·OS 설정·서명/RC. Assets 연결·앱/성능 인수는 후속 유지.

## 검증
- [x] 기준선/RED: actual attach→history→unlink→delete→restore/backup/reopen 시나리오로 D1 충족 여부를 직접 판정한다. 계약이 이미 구현되어 있으면 거짓 RED를 만들지 않고 기존 동작의 인수 evidence를 보강한다.
- [x] GREEN: missing-original no-write·history 보존·future backup 제외·old export/independent asset byte 보존·restart.
- [x] REVIEW: current/history authority·expected version·operation identity·asset root·backup membership과 exact durable readback.
- 명령: --locked --offline -j1/--test-threads=1, 기존 target/debug·same-Mac synthetic. 실제 PASS 범위를 넘는 Phase2/제품 완료 주장 금지.

## 결과
- 선행: task048 startup discovery/wiring scoped 완료, adapter15·Native17·소비자84·core29·main10 actual PASS. 기존8PASS/1FAIL upgrade fixture 근거와 보완은 task048에 보존한다.
- 다음: 실제 Native attach/restore/backup 입력과 저장 경로 확인→D1 통합 인수 tests→실제 결과에 따른 최소 보완.
- 확인된 실행 경계: DesktopDocumentAttachmentMutationRuntime Link/Unlink는 expected current token으로 version을 append한다. 기존 Native missing-asset restore test는 애초 원본이 없는 reference를 넣어 preview can_restore=false·command DOCUMENT_RESTORE_MISSING_DEPENDENCY를 검증한다. 실제 존재하던 publisher 원본을 task046 delete로 제거한 뒤의 D1 인수는 아직 없다. BackupRecoveryRuntime.create의 기존 reservation/Root guard 인수를 유지하고 실제 package membership/bytes를 추가 확인한다. Canonical roots는 document-versions/document-current-pointers이며 snapshot helper는 current/history를 모두 비교한다.
- 실제 인수 작성/실행: original runtime test에 두 시나리오 추가. 실제 Native create/link/unlink/delete 뒤 과거 첨부 restore preview/command는 missing으로 차단되고 current/history bytes·pointer·current association이 반복/reopen 후 unchanged인지 판정한다. Backup은 삭제 전 package에 raw 원본/독립 asset bytes가 실제 들어 있음을 먼저 확인하고 삭제 후 새 package 제외·old package byte 보존·독립 원본/Search·문서 보존을 판정한다. Production code 변경 없음. Session42708, /tmp/cabinet-original-deletion-restore-backup-acceptance.log, 결과 전 source 고정.
- 첫 실제 인수42708 actual exit0/19PASS/0ignored/0filtered. 기존 동작이 D1을 만족하므로 거짓 RED나 production 변경을 만들지 않았다. 다음 test-only 보강: backup fixture에도 actual link/unlink history를 남긴다. 새 package에서 deleted asset identity의 이력은 유지하면서 object bytes는 제외되어야 한다. 최신 Native test source3e446211666c227ff331685de8e4d852f6fae45b65224347ee772973b97953f5. Original19+authoring/attachment/backup 직접 소비자47147을 /tmp/cabinet-original-deletion-restore-backup-consumers.log에서 실행 중이다.
- 최신 Native47147 actual exit0/88PASS/5summaries/0ignored/0filtered: original19、backup operation5、backup recovery6、attachment17、authoring41. 새 backup도 첨부 이력을 보존하면서 삭제 bytes는 제외하고 old export/독립 asset과 canonical 문서 bytes는 unchanged다. Actual restore blocked/missing label·no-write·reopen PASS. Test-only 변경이며 source3e446211 시작/종료 동일. /tmp/cabinet-original-deletion-restore-backup-consumers.log.
- Phase2 gate: direct domain deletion state/ports claim·reference·journal/core command·preview·recovery 계약56757 실행 중(/tmp/cabinet-phase2-deletion-core-gate.log). 이후 direct adapter claim/reference/association/journal/catalog와 completion library를 검증한다. Phase2 전체 또는 Assets 활성화는 이 gate/review 전 완료로 표시하지 않는다.
- Core56757 actual exit0/43PASS/6summaries/0ignored/0filtered: domain lifecycle8、journal/reference/claim ports 각2、delete/recovery26、preview3. Adapter97023 actual exit0/246PASS/6summaries/0filtered: library167、association11、metadata19、journal15、references15、claim19. /tmp/cabinet-phase2-deletion-{core,adapter}-gate.log. Ignore4는 development timing3(인수 budget 대체 아님)와 parent가 --ignored/--exact로 직접 실행하는 isolated stdin-root subprocess helper1이다. Parent process-lock 계약 PASS, 미해소 기능 skip 없음.
- Review: actual link/unlink version과 canonical pointer를 사용해 history가 삭제 자격을 막지 않음을 확인했다. Preview/command guard·전체 journal recovery·claim/reference failure·completion ambiguity·replay/new-original 보호는 task046~048과 최신 직접 gate로 연결된다. Canonical current/history bytes·association·독립 original/Search·old package readback 및 새 package의 원본 포함/제외 precondition PASS. Test-only source3e446211 유지, production 변경/새 정책/API/환경/로그 없음. `git diff --check` PASS, 같은 target/debug 재사용, synthetic fixtures는 tests의 owned TempRoot Drop으로 정리한다.
- 완료/다음: Phase2/A2 backend 삭제·중단 복구·restore/backup D1 gate 완료. 사용자 Assets action은 아직 연결하지 않았으므로 활성화하지 않는다. 다음 task050은 기존 Assets의 backend preview/guarded command 표현 경계다. A3·A4와 최신 전체 기능·성능·실제 app/문서 인수는 미완료, 전체 목표 Active.
