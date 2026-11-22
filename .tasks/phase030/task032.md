# 작업 032: current attachment marker의 비리디렉션 경계
Status: Completed

## 목표
- [x] Phase1/A1: current attachment marker namespace/leaf redirect는 CorruptedProjection으로 실패하고 current association/외부 marker를 변경하지 않는다. Dangling redirect를 missing marker나 초기 projection으로 취급하지 않는다.
- 인수 기준: 실제 replace_current_document_attachments에서 root/workspace/document/leaf symlink no-write, 기존 Ready replay/partial Applying 재개/restore 보상 유지. 정상 missing marker만 초기 생성 가능.

## 범위
- local_current_document_attachment_projection.rs의 기존 read_marker 경계·직접 tests/source index. Snapshot/restore/non-authoritative writer도 동일 경계로 검증한다.
- 제외: marker 크기 정책/참조 수·schema/API/Domain 변경, association catalog 재설계, 일반 atomic publication 변경. 기존 unavailable-storage 오류 의미를 보존한다.

## 검증
- [x] RED: actual attachment projection writer가 valid redirected marker를 승인하고 association을 변경하는 실패 검출.
- [x] GREEN/REVIEW: valid/dangling redirect와 no-write·정상 replay/Applying/restore 직접 소비자.
- [x] Native attachment/Assets/authoring/backup 영향 회귀 및 source 확인.

## 결과
- 이전 goal turn은 task030 완료/task031 구현·직접 검증으로 Progress. 이번 task031 Native99 terminal PASS/source일치로 scoped 완료 승계.
- 현재 read_marker는 read_to_string만 수행; snapshot/restore/non-authoritative/normal writer가 이 경계를 공유한다. 실제 RED 전 결함 확정 아님.
- RED77024 terminal exit101/0PASS1FAIL/4filtered: actual attachment writer가 identity-root redirect를 승인(result.err=None, expected CorruptedProjection). Source005cfb69348b1e12ef1b4cc4dda9bb17ea042434bd2b6127a16ffa7ba6a2af46/testa15591cbe10bdad1b848b72eeebe9615a232ad0e8bdf547f2529cf351b40e7cd.
- 최소 보완: 명시적 app root field→read_marker4호출의 namespace/leaf 검사. Symlink 및 namespace non-directory는 CorruptedProjection; plain non-file leaf는 이전 StorageUnavailable 유지. 실제 missing만 None. Snapshot/restore/normal writer의 canonical mutation 전에 같은 경계 적용; API/schema/참조 수/크기 정책 변경 없음.
- GREEN/REVIEW: NOT RUN. 기존 target/debug/same-Mac synthetic 사용. 전체 Phase1/삭제 gate 미완료.
- GREEN/REVIEW70443 terminal exit0/51PASS/4summaries/0failed·ignored·measured·filtered: marker6/mutation22/restore9/startup restore14. 실제4깊이 valid/dangling/non-directory redirect의 no-write·외부 bytes/link 보존, 정상 Ready/Applying/replay와 restore 보상·startup 회귀 PASS. Command: cargo test -p cabinet-adapters --locked --offline --test local_current_document_attachment_projection_tests --test local_restore_document_revision_runtime_tests --test local_restore_projection_recovery_runtime_tests --test local_mutate_document_attachments_runtime_tests -- --test-threads=1. Source4567b69543696fd918fa33ff8c5c3ea9b5dd98f90a039b24ab8d19c4c04cbc4b/testac4be0cb370a44faf3e4f06c3b3749be18a3b595f345a91d5b51e23453c4366d. git diff --check PASS. Native gate 미실행.
- Native1819 실행 중: /tmp/cabinet-attachment-marker-namespace-native.log; attachment/Assets/authoring/backup/projection/QuickCapture6suites serial/locked/offline/no-fail-fast/show-output; 시작 core+platformd514f799/adapterdb9c210c/Native1e989d72. 기존20warmup/200sample/p95≤300ms 유지. Terminal 전 task 완료 아님.
- 후속 read-only: current reference reader의 marker budget은 이미1MiB인데 marker writer/read_marker는 byte capacity를 검증하지 않는다. AssetReference label은 길이 제한이 없고 mutation preflight는500개 개수만 검증한다. 별도 actual capacity RED와 pre-commit 소비자 대조가 필요하며 namespace 수정에 새 byte 정책을 섞지 않는다.
- Native1819 terminal exit0/136PASS/6summaries/0failed·ignored·measured·filtered: backup6/Assets16/attachment17/authoring41/projection38/QuickCapture18. Debug/serial warmup20/sample200 p95261ms≤300; windows274/243/245/261/264ms/max949 보존. 시작·종료 core+platformd514f799/adapterdb9c210c/Native1e989d72 일치. Direct51/Native136과 no-write/replay/restore 인수 기준으로 namespace 계약만 scoped 완료; 전체 Phase1/삭제/app 인수 및 capacity/durable publication 감사 미완료. 기존 target/debug 재사용·새 바이너리 경로/컨테이너/볼륨 없음. 후속 byte envelope는 독립 task에서 검증한다.
