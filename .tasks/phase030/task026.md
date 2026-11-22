# 작업 026: Journal discovery의 bounded directory 선택
Status: Completed

## 목표
- [x] Phase1B/A1: production private restore/attachment page discovery가 디렉터리 크기에 비례하는 전체 PathBuf 목록을 유지하지 않는다.
- 인수 기준: 기존 limit1..1000에서 저장된 후보/경로 buffer≤limit(처리 중 단일 entry 제외), unsorted/mixed-state 입력에서도 exact path 순서의 다음 page 일치, malformed/redirect/16KiB/exact filename 검사 유지. Public legacy prefix 의미 보존, current/history mutation 없음.

## 범위
- local_document_operation_journal.rs 내부 page 선택과 직접 unit/journal/restore/attachment tests만 수정한다. 현재 record parser/namespace/atomic publication/Root→Doc/runtime guard는 유지한다.
- 필요한 작은 Tidy First로 ordered directory selection seam을 동작 보존 추출하고 baseline을 확인한다. 그 뒤 actual retained buffer RED→streaming bounded selection을 별도로 수행한다.
- Public prefix를 강제로 전체 스캔 계약으로 변경하지 않는다. Typed advisory page는 authority가 아니며 lease 안 exact reload를 계속 요구한다. 저장 schema/index/환경/로그/MCP/API 변경 없음.
- 캐시64MiB 상한·전체 fairness/import/Home budgets·삭제 활성화는 제외. 새 수치를 채택하지 않고 기존 page limit를 buffer bound로 사용한다.

## 검증
- [x] TIDY: 기존 ordered path 수집 seam 추출→직접 journal/restore/attachment baseline 유지.
- [x] RED: actual production selection seam의 retained buffer가 page limit를 초과함을 unsorted 입력에서 검출. Mixed-state/page 경계는 GREEN/REVIEW에서 추가한다.
- [x] GREEN/REVIEW: retained bound, stable next page, malformed/redirect/identity와 private/public 동작 대조 및 직접 영향 suites.
- [x] Native restore/attachment/projection 영향 gate terminal/source 일치.

## 결과
- 선행: task025 REVIEW65PASS/Native132PASS/source 일치 종료 후 착수. Existing target/debug 재사용, 기존 dirty 변경 보존.
- 현재 근거: restore와 attachment scanners는 read_dir→전체 PathBuf collect→sort 뒤 결과 limit를 적용한다. 결과 Vec의 limit는 directory allocation bound를 증명하지 않는다. 먼저 동작 보존 seam을 추출한다.
- Tidy98946 시작: `/tmp/cabinet-journal-directory-selection-tidy.log`, lib+직접 journal/restore/attachment3suites. 기존 전체 경로 수집/JSON-only/sort/early directory error를 collect_sorted_journal_paths로 동작 보존 추출하고 두 scanner가 동일 seam을 사용하게 했다. Count observer는 주입된 pure test callback이며 production은 no-op, 환경/로그/global state 없음. Public prefix/record parser/limit/after/recovery behavior는 아직 변경하지 않았다. Unsorted JSON/lock/error propagation 단위 baseline만 추가했다. 종료 전 baseline PASS 또는 bounded 구현 완료 아님.
- 현재98946 동일 handle poll live/terminal 미확인. Cargo64228은 앞선 ps에서 관측했고 후속 read-only ps/fingerprint4673 및 ps/log73234도 tool handle live로 반환되어 같은 handle을 유지한다. 빈 출력이나 관측 timeout으로 재시작하지 않는다. Covered Rust/test 추가 변경 없음. 다음 재개에서 세 handle 종료/실제 진행을 확인하며 diagnostic handle은 검증 PASS 근거가 아니다.
- 최신98946 관측: diagnostic4673/73234는 실제 terminal exit0이며 journal SHAbfb8cb6278bf6f8d7f78af7ed3ab1585aef70f8ec2ab61ac9ca69e5b19356ecd를 반환했다. 같은 baseline Cargo64228은compile→3:23 adapter unit65306→4:27 journal66817→6:21 attachment67274로 진행했다. 지문 유지/git diff --check PASS; 전체 terminal 전 Tidy 완료나 bounded 구현을 주장하지 않는다. Source/test/실행 재시작 변경 없음.
- Tidy98946 terminal exit0, journal source bfb8cb6278bf6f8d7f78af7ed3ab1585aef70f8ec2ab61ac9ca69e5b19356ecd 일치: `/tmp/cabinet-journal-directory-selection-tidy.log`. 동작 보존 추출 종료 후에만 actual retained-count RED를 추가한다. 기존 public/private parser 순서와 early directory error는 그대로다. 이 baseline을 buffer bound 구현 완료로 취급하지 않는다.
- Tidy 종료 합계156PASS/4summaries/0failed·ignored·measured·filtered/warnings0(lib91/journal29/attachment22/restore14)를 확인했다. RED4863 시작: `/tmp/cabinet-journal-directory-selection-red.log`, --lib private_page_directory_buffer_is_bounded_by_requested_limit. Actual shared production collector의 retained count를 local observer로 측정하며 unsorted5000-path generator는 fixture 전체 Vec를 미리 만들지 않는다. Requested page limit2와 peak를 비교한다. 현재 collector는 limit를 전달받지 못하고 전체 경로를 유지하는 기존 behavior이며 RED 테스트 추가 외 production 변경 없음. Public prefix/metadata parser 기능 검증은 후속 bounded collector와 실제 private page consumer 대조에 포함한다.
- RED4863 현재 same handle live, actual Cargo70196(parent69958) 명령 일치/23초 경과 확인. Red 추가 후 journal SHA ba055c932e3afc4ec477f4fa112b17f50d9c21c8b00de7a5cfbfb0ce41b8169e, git diff --check PASS. 종료 전 행동 RED로 판정하지 않으며 source/test 추가 변경·중복 실행 없음.
- RED4863 terminal exit101/0PASS1FAIL/91filtered/0ignored: `/tmp/cabinet-journal-directory-selection-red.log`. Actual retained count5000가 요청 page limit2를 초과한 지정 assertion에서 실패했다. Threshold/입력/최종 정렬 기대는 유지한다.
- 최소 보완: PublicPrefix와 BoundedRecovery를 private mode로 분리하여 공개 prefix의 정렬/early stop은 기존 collector로 유지한다. Production private after-page는 streaming entries→기존 bounded/plain/exact typed parser→state/kind filter→정렬된 최대limit 후보만 유지한다. Cursor 전/선택 page 밖 JSON도 검증하며 실패는 partial page가 아닌 error. 새 숫자·저장 schema·환경·로그·Root→Doc/runtime 권한 변경 없음. Shared read_discovery_record/scan_record_page는 두 기존 scanner의 중복 I/O만 같은 소유 모듈에서 묶었다.
- RED observer 테스트는 새 production private collector에 requested limit를 명시적으로 전달하도록 호출 setup만 변경했으며 동일5000/limit2/buffer assertion은 유지했다. 기존 legacy baseline 테스트도 별도로 유지한다. Mixed filtering/cursor-before corruption/page-full 뒤 corruption/invalid limits/directory errors를 추가해 GREEN93523(lib+직접3suites)을 실행 중이다. Public/native consumer로 실제 private routing도 후속 판정하며 terminal 전 PASS/완료 아님.
- GREEN93523 terminal exit0/158PASS/4summaries/0failed·ignored·measured·filtered/warnings0, journal f7fb5821 일치: `/tmp/cabinet-journal-directory-selection-green.log`. Lib93/journal29/attachment22/restore14 직접 소비자 결과이며 Native/전체Phase1 완료가 아니다.
- REVIEW21061 시작: `/tmp/cabinet-journal-directory-selection-review.log`, 같은 lib+직접3suites. 실제 synthetic journal에 reverse insertion으로 committed/pending/claimed restore·committed attachment·비대상 update를 섞어 persist/reopen하고 모든4 private entry의 exact 다음 page와 empty 끝을 검증한다. Late corrupt JSON은 공개 limit1 prefix 성공을 유지하지만 private page/cursor 이후 스캔은 CorruptedJournal이며 모든 기존 bytes를 보존하는지 비교한다. Journal SHA f352b0114339ec61d97fb328b8f5fdc840ec965d40809ae362d54b795c459671; production은 GREEN과 동일하고 테스트만 추가했다. 승인된 캐시 정책은 별도 후속 task이며 여기서 구현하지 않는다.
- REVIEW21061 terminal exit0/159PASS/4summaries/0failed·ignored·measured·filtered/warnings0(lib94/journal29/attachment22/restore14): `/tmp/cabinet-journal-directory-selection-review.log`. 실제4종 private page가 production runtime의 after 호출과 연결됨을 소스로 확인했다. 5000/limit2 retained bound, 실제 mixed-state/reopen/exact next page·public prefix/late 및 before-cursor corruption/no-write 검증이 통과했다. Whole-directory 반복 스캔의 시간/fairness 개선 완료를 주장하지 않는다.
- Native14307 영향 gate 시작: `/tmp/cabinet-journal-directory-selection-native.log`, 기존 target/debug/serial을 재사용하고 같은 source의 authoring/mutation/attachment/projection/repair/backup/roundtrip을 실행한다. 시작 adapter tree1f577584183d8ba8b658ef99564bb773423f7811ce2eb7c097debc62cf06fa45 / Native treef1cc53da44ff5afb9d899c95a613ed7cfd88241614cddbbfa5bddb6929d5b5d1 / Native manifest9710b8d0faa0d51b142fbb3f0fe72f5eee72e24292d9f7f189f6828abca3ee25 / lock73e5f33959987b8c807c039498d53e98cc774bf4ceb7adc263fe403e40ce9703. Terminal 전 PASS/전체Phase1 완료가 아니다.
- Native14307 terminal exit0/132PASS/7summaries/0failed·ignored·measured·filtered/warnings0: backup6/attachment17/authoring41/mutation17/repair12/projection38/roundtrip1. Adapter tree1f577584/Native treef1cc53da/manifest9710b8d0/lock73e5f339 시작·종료 일치; git diff --check PASS. RED→bounded collector→직접159PASS/Native132PASS로 선언한 selection-buffer 계약만 완료. 공개 prefix는 유지하며 전체 fairness/Phase1/제품 인증은 미완료다.
- 다음: 승인된 Home 캐시64MiB 경계를 별도 task027에서 구현·검증한다.
