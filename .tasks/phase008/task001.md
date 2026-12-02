# 작업 001: Workspace Mode Capability Contract
Status: Completed

## 목표와 범위
- [x] Personal local과 shared workspace의 core capability/release 상태를 platform-neutral value contract로 표현한다.
- [x] shared mode가 현재 macOS local release scope를 확대하지 않음을 테스트한다.
- 제외: server/identity/search adapter, UI, deployment와 기준 문서 scope 동기화.

## 방법 선택
- 현재 순간: workspace domain에는 mode capability가 없고 client capability는 UI runtime 표현에 한정된다.
- 대상 언어·실행 단위: Rust, `cabinet-domain` value contract와 focused unit test.
- 지배적 위험: shared를 현재 구현 또는 release-certified로 오표시하거나 domain에 transport/platform 의존성을 넣는 것.
- 선택한 방법론·패턴: TDD, immutable value object와 bounded enum.
- 검증 근거·종료 기준: domain test가 local dependency 금지와 shared deferred state를 증명하고 `cabinet-domain` test가 통과한다.

## 검증
- [x] RED: `workspace_tests`가 신규 symbol unresolved로 실패했다.
- [x] GREEN: 최소 domain value contract와 export를 추가하고 집중 테스트를 통과시켰다.
- [x] REFACTOR: `cargo fmt --check`와 focused test로 재검증했다.
- [x] DOCS: `crates/cabinet-domain/src/source.md`와 public declaration 문서를 동기화했다.
- [x] REVIEW: domain-only dependency, deferred release scope와 diff를 확인했다.

## 결과
- 변경: `workspace.rs` mode/capability policy, focused test와 domain source index.
- 테스트: `cargo test -p cabinet-domain --test workspace_tests --locked --offline` -> PASS (5).
- 문서: `crates/cabinet-domain/src/source.md` 추가, declaration docs 완료.
- 위험/다음: shared adapter 구현 없이 deferred capability를 available로 바꾸지 않는다; task002에서 기준 문서를 동기화한다.
