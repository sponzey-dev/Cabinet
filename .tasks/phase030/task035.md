# 작업 035: 일반 첨부 association 조회의 기존16KiB 읽기 계약 일치
Status: Completed

## 목표
- [x] Phase1/A1: list_documents/list_assets/reference_count와 link replay가 complete current-reference와 같은 파일별16KiB 상한을 사용한다. 초과 existing record를 성공/부분 목록/참조0으로 반환하지 않고 기존bytes를 보존한다.
- 인수 기준: 유효 checksum을 유지한 직전/정확/초과 기록, Unicode, reopened catalog, link replay를 실제 filesystem으로 판정한다. 범위 밖 파일이나 original/history를 변경하지 않는다. 정상 공유/link/unlink/replay·restart와 기존300ms 기준을 유지한다.

## 범위
- DurableAssetAssociationCatalog의 private read와 직접 public consumers, 기존tests. 기존16KiB producer/complete-snapshot 계약을 승계하고 새 threshold/domain/API/형식/원본 크기 정책은 추가하지 않는다.
- bounded helper의 plain leaf 요구는 직접 영향 테스트로 검증한다. 전체 namespace·path identity·dangling exists 분기와 unlink admission의 독립 이슈는 잔여 감사에 명시하고 이 완료로 대체하지 않는다. 승인된1MiB 제어 기록 작업도 별도다.

## 검증
- [x] RED: oversized이지만 기존 decoder가 읽을 수 있는 실제 record가 일반 목록에서 성공함을 검출한다.
- [x] GREEN/REVIEW: 기존16KiB bounded read, typed corruption/StorageUnavailable 구분, boundary/raw bytes/no partial 결과·plain leaf·reopen.
- [x] 직접 association/current-reference/attachment/restore/recovery·Native 소비자와 기존300ms/source 일치.

## 결과
- 최종 판정: Native78299 terminal exit0/141PASS/7summaries/0failed·ignored·filtered, `/tmp/cabinet-association-bounded-read-native.log`. QuickCapture debug/serial20warmup200samples p95272ms≤300, windows266/260/281/245/279ms,max813ms. 종료 grouped core52cbf01c/adaptersd4a482e5/Native1e989d72 및 세manifest가 위 시작SHA256와 정확히 일치했다. Direct88/capacity7과 함께 기존 association read16KiB 계약만 scoped 완료한다. 과거309ms 등 FAIL은 보존하고 전체Phase1·삭제·최신 package 완료로 확대하지 않는다. git diff --check PASS; 변경은 지정private read·기존tests·상태문서에 한정, 환경/로그/API/원본크기 정책 변경 없음. 기존target/debug 재사용·새binary/Docker 없음. 다음은 명시해 둔 association namespace/path/dangling/unlink authority의 실제 RED다.
- Final DIRECT74551 terminal exit0/88PASS/7summaries/0failed·ignored·filtered: association6/current-reference15/marker8/legacy12/attachment24/restore9/recovery14. Occupied plain directory=StorageUnavailable와 bounded oversized/alias 오류를 동시에 확인했고 공유/link/unlink/부분실패/restore/reopen/retry가PASS했다.
- Native78299 실행 중: `/tmp/cabinet-association-bounded-read-native.log`; cargo test -p cabinet-desktop-shell --locked --offline --no-fail-fast --test document_authoring_runtime_tests --test document_attachment_mutation_runtime_tests --test document_assets_runtime_tests --test backup_operation_runtime_tests --test backup_recovery_runtime_tests --test projection_runtime_tests --test quick_capture_runtime_tests -- --test-threads=1 --nocapture. 시작 groupedSHA256 core52cbf01c69fb6796db7c863a06c4509f3e4f0aee66ad6f9e0c789e0cf3f0ed9b/adaptersd4a482e5cf51106cf92e560fe0a39402759b0b7d391e828a163f478798d04e82/Native1e989d72b05a311b0875c644cd094410087b2c3a6f8626c73a0f9cc9352c63e7; Cargo.tomlfa146d4d/Cargo.lock73e5f339/Native.toml9710b8d0。Group method각디렉터리 rg --files→sort→fileSHA256→groupSHA256, core=domain/ports/usecases/core/platform. 기존target/debug 재사용; terminal/source 일치/QuickCapture20warmup200sample p95≤300ms는미확인이다. 이전실패보존/새binary·Docker없음.
- Capacity78192 terminal exit0/7PASS/103filtered: association exact codec preflight와 첨부 marker aggregate/Unicode/exact Ready snapshot·known-version compensation·partial link failure/reopen retry·matched publication을 변경 association source에서 재검증했다. Producer16KiB/marker1MiB 상한이나 Applying/Ready 복구 규칙은 변경하지 않았다. Final production SHA256 a3cd722891f53e0d6dbefae9f455046e02da45892becb1ba52e2e4144e894955, test115d0c66805d35db4f6512331874632e8a83df48e13bfbb0ac3d78cf82eb0ac7; git diff --check PASS. Direct74551는 같은 handle로 계속 진행 중이다.
- Review RED57039 terminal exit101/0PASS1FAIL/5filtered: bounded helper만 적용하면 occupied plain directory가기존StorageUnavailable 대신CorruptedRecord가 된다. Initial metadata에서 symlink=CorruptedRecord/plain nonfile=StorageUnavailable을 구분한 뒤 bounded helper로 읽어 기존 오류 의미를 보존하도록 최소 보완했다. Missing/observed disappearance도StorageUnavailable이다. Direct7suite를 변경 source에서 다시 실행한다.
- First GREEN65603 terminal exit0/87PASS/7summaries/0failed·ignored·filtered: association5/current-reference15/marker8/legacy12/attachment24/restore9/recovery14. Valid checksum near/exact16KiB·Unicode·4consumer replay/reopen·complete snapshot/bytes 보존, oversized4consumer 오류/bytes 보존, readable symlink leaf 차단 PASS. Review에서 기존 occupied plain directory StorageUnavailable 의미를 별도 테스트로 확인하며 source가 변경되면 관련 소비자를 다시 실행한다. Native/최종source는미확인이다.
- RED84866 terminal exit101/0PASS1FAIL/2filtered: valid checksum leading-zero padded16,385byte association가 list_documents에서 성공 반환(result.err=None)했다. 일반4consumer 호출과 readback을 모두 수행한 뒤 최초 assertion에서 실패했다. 목록 결과만으로 잘못된 성공을 확인했으며 나머지 결과를 이 RED 출력으로 추정하지 않는다. Own synthetic fixture는 assertion 전에 정리했다.
- 최소 보완: private read를 기존 shared bounded/plain helper로 교체하고 기존16KiB를 재사용한다. Size/redirect/corruption은CorruptedRecord, I/O/observed missing은StorageUnavailable; 새 error/API/producer 정책은 없다. Near/exact16KiB Unicode record의4consumer+complete snapshot/reopen/bytes 보존과 readable symlink leaf 차단을 review 테스트로 추가했다. Dangling exists/ancestor/path identity/unlink의 독립 감사는 아직 남는다.
- Source 근거: complete snapshot은16KiB와 plain leaf를 검사하지만 private read는 무제한 read_to_string이다. list_documents/list_assets/reference_count 및 link AlreadyLinked에서 호출된다. Producer는 task033에서 same16KiB preflight를 적용했으므로 변경하지 않는다. Actual RED 전까지 결함 확정은 하지 않는다.
- 다음: 기존 checksum에 leading zero를 덧붙여 동일 semantic record의 byte 경계를 재현하고 일반 조회/재시도의 결과와 원본 보존을 비교한다.
