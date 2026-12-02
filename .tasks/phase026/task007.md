# 작업 007: legacy 작성 명령과 canonical current의 일치
Status: Completed

## 목표와 범위
- [x] legacy Create/Update 결과가 canonical current/version/attachment와 같고 query 및 재시작에서 유지된다.
- [x] Rename·stale expected version은 canonical current를 덮어쓰지 않고 Root→Doc·complete scope·handoff/readback을 유지한다.
- 제외: constructor/시작 migration 보호(다음 작업), 신규 API/UI, Canvas/Search/backup 참여와 삭제 runtime/package.

## 방법 선택
- 현재 순간: Native canonical bridge·조회·Rename handoff와 삭제 identity 재사용 차단 완료; Native98 및 adapter491 PASS/failed0/exit0/warnings0.
- 대상 언어·실행 단위: Rust local adapter와 Native authoring composition, actual synthetic roots.
- 지배적 위험: newer-current rollback, Unknown의 false-empty 승격, 부분 실패 및 재시도 중복.
- 선택한 방법론·패턴: 실제 legacy characterization·혼재 writer·실패/restart RED, authoritative current와 compatibility bridge, borrowed Root→Doc.
- 종료 기준: 기존 DTO/version/history 보존, Known/Ready/current 일치·same-request repair·stale no-write와 영향 package terminal PASS 및 문서/리뷰.

## 검증
- [x] RED: query parity·stale rollback, missing-original·pointer fallback, Claimed prepare failure, Rename false-success와 삭제 identity 재사용 assertion failure.
- [x] GREEN: 공통 prepare/CAS/journal/recovery·canonical readback과 Native 연결; authoring37 및 영향 Native7 suites PASS.
- [x] REFACTOR: authority 파일만 targeted rustfmt; full adapter 회귀491 PASS/exit0. 불필요한 구조 변경과 기존 dirty Native 전체 포맷 없음.
- [x] DOCS: module/public/source indexes·major5·context/state 동기화; terminal 결과만 후속 반영한다. Plan 목표·단계 계약 변경 없음.
- [x] REVIEW: exact-origin Root→Doc·expected/fingerprint·complete refs/bytes·same-request recovery·handoff/readback, bootstrap config/로그 비노출·targeted diff 확인. Native98·adapter491 및 diff-check PASS.

## 결과
- 변경: canonical bridge는 explicit version/snapshot identity를 유지한다. Complete physical refs에서 새 Known snapshot을 만들고 old Unknown은 수정하지 않는다. Identical journal fingerprint와 exact candidate current만 replay를 허용한다. Claimed without preparation만 fresh guard 뒤 재구성하고 corrupt/existing preparation은 덮어쓰지 않는다.
- 조회/보호: canonical pointer/snapshot/live body 일치를 요구하고 corruption을 private fallback으로 숨기지 않는다. Missing pointer에 retained history가 있으면 current fallback을 거부한다. Fresh creation의 deleted identity reuse는 journal/pointer/version write 이전 Conflict다.
- Handoff: projection/event failure는 recovery-required다. 같은 요청의 restart repair는 history/work 비중복이며 Rename도 실패를 성공으로 반환하지 않는다.
- Fixtures: private legacy layout을 직접 만들어 migration characterization을 보존했다. Inbox의 동일 clock nonce 동시 공유 RED(8명→1경로) 후 atomic directory claim으로 분리했다. 초기 capture failure의 직접 원인이라고 단정하지 않는다.
- 집중 adapter: authority10 PASS/failed0/ignored0/exit0; create/update/replay·old Unknown/new Known·prepare failure repair 포함. 최신 history guard도 전체 package에서 통과했다.
- 최신 Native: authoring37+mutation17+attachment14+Inbox5+capture15+migration9+roundtrip1 =98 PASS/failed0/ignored0/exit0/warnings0. `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml`의 위7 test targets, `--locked --offline -- --skip durable_quick_capture_success_p95_is_within_three_hundred_milliseconds` 적용; 성능1 제외. Log: cabinet-task007-native-verified.mrqxncGm8E.
- Adapter package: `cargo test -p cabinet-adapters --locked --offline` ->491 PASS/failed0/ignored1/109 summaries/exit0/warnings0. log cabinet-task007-adapters-all.4xfjV0Z3vK; session56924 terminal. ignored workspace_claim_child는 부모 테스트가 별도 process에서 실행한다. 과거488을 중복 합산하지 않는다.
- 문서: major5와 Native/adapters indexes·publish declaration을 실제 연결/98 근거로 정정했다. 변경 index3개 exact147 paths/missing0/duplicates0, git diff --check PASS; context hash valid.
- 다음: task008은 authoring constructor의 private revision migration, projection constructor의 selected-root migration, main의 store migration 참여를 보호한다. 전체 writer 보호 전 삭제 action 비활성; task007 완료는 전체 개발/최신 app·DMG 인증이 아니다.
