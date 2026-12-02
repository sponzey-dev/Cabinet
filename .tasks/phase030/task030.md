# 작업 030: current revision identity의 비리디렉션 경계
Status: Completed

## 목표
- [x] Phase1/A1: current revision identity의 root/workspace/document directory 또는 leaf가 symlink이면 외부 identity를 current 증거로 인정하지 않고 canonical current/외부 target을 변경하지 않는다.
- 인수 기준: 실제 ProjectCurrentDocumentRevisionUsecase→local writer에서 정상 replay/restart는 유지; valid foreign identity와 dangling redirect는 CorruptedProjection/no-write. Directory 대신 일반 파일도 명시적 오류다. 실패를 identity 미존재로 간주하지 않는다.

## 범위
- 소유 모듈: local_current_document_revision_projection.rs, 직접 integration tests와 source index. 기존 app root를 명시적으로 보관하고 load_identity의 directory/leaf 검증을 추가한다.
- 제외: 새 크기 정책, attachment marker/queue, schema/public API 변경, 일반 atomic writer 재설계. Restore repair도 같은 load 경계를 사용하므로 직접 restore 소비자 회귀한다. Durable publication의 별도 잔여 감사는 유지한다.

## 검증
- [x] RED: 실제 writer에 valid foreign identity directory/leaf redirect를 주입하여 no-write 오류가 현재 실패하는지 확인.
- [x] GREEN/REVIEW: directory/leaf/dangling/non-directory, 정상 legacy migration/replay/direct restore 소비자 검증.
- [x] Native authoring/mutation/restore 영향 및 source identity 확인.

## 결과
- 이전 goal turn: 계획·주요 문서의 authoritative 상태 갱신으로 Progress. task029 scoped 완료/Phase1 전체 미완료 승계.
- read-only: load_identity는 read_to_string을 직접 호출하고 기존 atomic write가 parent를 생성한다. Namespace redirect의 실제 결함 여부는 RED 전까지 미확정이다.
- 빌드 자원: 기존 target/debug 재사용; 테스트 fixture만 임시 격리. 사용자 데이터·환경·foreign process 변경 없음.
- RED57521 terminal exit101/0PASS1FAIL/4filtered: actual writer가 depth0 identity-root symlink를 받아들여 성공했다(result.err=None, expected CorruptedProjection). Source c44851ae/test4b528e61. 나머지 깊이는 이 첫 실패 이후 미실행이다.
- 최소 보완: constructor의 app root를 명시적 field로 보관하고 기존 directory validator와 leaf symlink_metadata를 load_identity 전에 적용한다. Directory/leaf redirect는 CorruptedProjection, 진짜 missing만 None, I/O는 StorageUnavailable로 유지한다. 기존 restore repair도 이 검사를 사용한다. 크기 정책/schema/port/Domain/UI는 변경하지 않는다.
- GREEN55481 terminal exit101/17PASS2FAIL/3summaries. Revision5/catalog5PASS; restore7PASS2FAIL. 기존 occupied identity directory를 CorruptedProjection으로 바꾸면서 restore의 unavailable-storage compensation fallback을 막아 prior pointer가 유지되지 않았다. 기존 assertions는 유지한다.
- 회귀 보완: non-redirected occupied leaf는 이전 StorageUnavailable 분류 유지, symlink만 CorruptedProjection. Directory namespace의 non-directory/redirect는 CorruptedProjection. Restore fallback을 넓히거나 corrupt 증거를 승인하지 않는다. Review에 4깊이 dangling/regular-file obstruction의 first publication no-write를 추가했다.
- REVIEW11868 terminal exit0/20PASS/3summaries/0failed·ignored·measured·filtered: revision6/catalog5/restore9. Command: cargo test -p cabinet-adapters --locked --offline --test local_current_document_revision_projection_tests --test local_restore_document_revision_runtime_tests --test local_current_document_projection_catalog_tests -- --test-threads=1. Source71f994e643b3eb369769662f60eaa44a3637ba0c6885b2695e8559840f2895ca/test6f28adf5ef6be69295b011d248f9697a129b5ccef7a2207fbab4f55afe6a94d8. Redirect 4깊이 모두 current/foreign bytes와 symlink 보존; dangling/non-directory 4깊이 모두 최초 publication 없음; legacy/replay/restore compensation PASS. git diff --check PASS.
- Native91003 실행 중: /tmp/cabinet-current-identity-namespace-native.log; 기존6suites serial/locked/offline/no-fail-fast/show-output. 시작 core+platformd514f799/adapter9d514994/Native1e989d72, manifests/lock은 task029와 일치. Identity capacity/durable publication 잔여 감사는 namespace-only task로 인증하지 않는다. 전체 Phase1/삭제 gate 미완료.
- Native91003 terminal exit0/131PASS/6summaries/0failed·ignored·measured·filtered; QuickCapture debug/serial warmup20/sample200 p95264ms≤300. Windows264/251/261/256/300ms와max847 유지. 시작·종료 core+platformd514f799/adapter9d514994/Native1e989d72 일치. 직접20PASS와 실제 no-write/replay/restore 인수 기준으로 이 namespace 계약만 scoped 완료. 최신 full Phase1/삭제 runtime/Assets/app gate는 여전히 미완료다. 신규 capacity 정책이나 durability 제거 없음. 기존 target/debug를 재사용했고 대체 바이너리/컨테이너/볼륨 생성·삭제 없음.
- 후속: 실제 Native import의 post-commit asset search recovery repository가 namespace 검증 없이 record/list/complete를 수행하는 후보를 확인했다. 다음 독립 task에서 실제 RED로 판정한다.
