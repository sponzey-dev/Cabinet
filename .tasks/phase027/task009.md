# 작업 009: whole Search recovery 입력 namespace·완전성 검증
Status: Completed

## 목표와 범위
- [x] current-document workspace discovery는 app-root/current namespace redirect·손상·decoded alias·limit 초과를 complete-or-error로 거부하고 limit+1에서 중단한다. asset-only workspace 전체 인증은 아니다.
- [x] generation record 조회/생성/교체는 root/directory/record redirect와 bounded payload를 변경 없이 거부한다. namespace 검증은 authority의 대체가 아니다.
- 제외: actual generation/rebuild/repair의 outer store authority/borrowed proof 실행, status Graph enqueue, backup, 삭제 action, app/성능 인증. 다음 maintenance task에서 동일 proof를 연결한다.

## 방법 선택
- 현재 순간: actual RED7(redirect4/decoded alias1/bound2)을 해소했다. Catalog parent·decoded identity/quota와 generation namespace·8KiB roundtrip payload/reads를 검증하며 current-only 의미·schema1/CAS를 유지한다. Adapter16/Native32 terminal PASS. whole-store authority와 asset-only discovery/rebuild는 다음 task 범위다.
- 대상 언어·실행 단위: Rust cabinet-adapters 및 actual synthetic filesystem integration tests.
- 지배적 위험: redirected/false-empty workspace discovery로 incomplete rebuild 성공, 외부 generation record 변경·무제한 입력과 namespace 검증을 whole-store authority로 오인.
- 선택한 방법론·패턴: 실제 parent/leaf redirect no-write RED → bounded safe namespace reads와 write preflight → 기존 codec/CAS·current-only 의미 유지. 별도 권한·플랫폼·제품 계약 확대 없음.
- 검증 근거·종료 기준: Root/current-directory/record redirect, dangling/oversized/corrupt/early-limit, clean/stable-order 및 generation roundtrip/CAS focused PASS; 관련 Native startup/repair 회귀, API/module/source index·plan/state 동기화.

## 검증
- [x] RED: 실제 namespace redirect4·decoded alias1·valid oversized read/create2가 허용되는 actual RED7 확인, compile 오류 아님.
- [x] GREEN: bounded complete-or-error, no-write namespace/payload preflight, replace redirect/Root dangling 추가 검증 및 영향 Native PASS.
- [x] REFACTOR: 2개 대상 adapter만 format; Codec/schema/public port 변경이나 대규모 이동 없음.
- [x] DOCS: module/API/index·major5/plan/state/context scoped 의미 동기화.
- [x] REVIEW: early limit은 extra entry metadata/parse 전에 종료, decoded aliases는 dedup하지 않고 거부. Read는 metadata+8KiB+1 bound, write는 encode 전 field limit과 roundtrip/size를 검증. Path check/CAS를 mutation authority로 취급하지 않음.

## 결과
- 변경: `local_current_workspace_catalog.rs`의 부모/alias/early quota와 `durable_search_projection_generation_repository.rs`의 root/directory/leaf admission·bounded read/write roundtrip. Current catalog는 여전히 current-document namespace만 읽고 history/asset-only completeness를 추정하지 않는다.
- RED: `cargo test -p cabinet-adapters --test local_current_workspace_catalog_tests --test durable_search_projection_generation_repository_tests --no-fail-fast --locked --offline` session94466 exit101, baseline7 PASS/new7 FAIL/warnings0(`/tmp/cabinet-recovery-input-complete-red.log`).
- GREEN: 같은 focused command session7178 14 PASS/exit0 후 replace/root-dangling coverage 추가 final session96143 16 PASS/failed0/ignored0/warnings0/exit0(`/tmp/cabinet-recovery-input-focused-final.log`).
- 영향: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test projection_runtime_tests --test projection_repair_operation_runtime_tests --locked --offline` session25103 terminal32 PASS/failed0/ignored0/warnings0/exit0(`/tmp/cabinet-recovery-input-native-impact.log`). Namespace/input 경계만 인증; actual whole-store rebuild/repair·app·성능 인증 아님.
- 문서: API/module/adapter source index·major5/plan/state/context 동기화; adapter index103 paths/missing0/duplicates0 및 diff check PASS.
- 위험/다음: 이후 generation activation/rebuild/repair는 whole-store/journal outer proof를 유지하며 기존 per-work writer에 borrowed admission을 전달해야 한다. 삭제 action은 Phase2 전체 완료 전 비활성.
