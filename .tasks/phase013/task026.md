# 작업 026: DOC-09 내부 Git version engine RC 범위 결정 근거
Status: Completed

## 목표와 범위
- [x] ROADMAP의 내부 Git engine 명시와 PROJECT/AGENTS의 backend-neutral local version-store 계약을 비교한다.
- [x] 현재 `VersionStore` port·file-backed adapter·history/diff/restore 증거를 확인해 구현/출시 영향이 다른 선택지를 제시한다.
- 제외: 사용자 결정 전 backend 변경, dependency 추가, migration, Roadmap 요구 완화, 다른 컴퓨터 테스트.

## 방법 선택
- 현재 순간: plan DOC-09는 RC에서 내부 Git engine을 구현할지 Roadmap 장기 목표로 이월할지 사용자 결정을 요구한다. task024/025의 최신 local package와 성능 gate는 통과했으며 구현 변경은 없다.
- 대상 언어·실행 단위: Markdown contracts, Rust `VersionStore` port/file adapter and current local tests.
- 지배적 위험: 명시적 Roadmap 요구를 권한 없이 낮추거나, 반대로 사용자 가치가 입증되지 않은 저장소 backend/migration을 RC 필수로 확장하는 것.
- 선택한 방법론·패턴: evidence review only; upstream contract와 current implementation/test를 대조하고 권고와 실행 선택을 분리한다.
- 검증 근거·종료 기준: 정확한 문서/code/test 근거, 각 대안의 비용·영향, 권장안과 user decision question을 작성한다. 결정 전 product docs/backend는 유지한다.

## 검증
- [x] BASELINE: ROADMAP, PROJECT, AGENTS, VersionStore port and LocalVersionStore/test evidence compared; focused adapter suite passed 14/14.
- [x] GREEN: recommendation separates user-visible history/diff/restore capability from whether an internal Git backend is an RC requirement.
- [x] REFACTOR: Not required: no production code change.
- [x] DOCS: No product/contract decision written before approval; this task records evidence and options only.
- [x] REVIEW: no Git CLI, secret, user data, migration or other-computer action; conflicting authoritative requirements remain explicit.

## 결과
- 변경: 없음. ROADMAP §1/§stage1/인프라 완료 조건은 internal Git backend를 요구한다. PROJECT·AGENTS는 user-facing version-store capability와 no-Git-CLI를 요구하나 internal backend를 금지하지 않는다. `VersionStore` port는 append/read/paginated history contract이며 current `LocalVersionStore` is file-backed; Cargo.lock/manifests에는 git2/gix/gitoxide/libgit2 dependency가 없다.
- 테스트: `cargo test --locked --offline -p cabinet-adapters --test local_version_store_tests` → 14 passed. 최신 task024 packaged smoke에서 document history/diff/restore workflows도 포함되어 있다.
- 문서: 현재 사용자-facing history/diff/restore requirement와 ROADMAP engine implementation requirement는 다르다. 추천은 internal Git backend를 이번 RC gate에서 이월하고 file-backed adapter를 유지하며, user-facing contract/테스트는 유지하는 것이다. 이는 ROADMAP scope 변경이므로 사용자 승인 전 어떤 기준 문서도 수정하지 않는다.
- 위험/다음: Git backend를 RC 필수로 유지하면 embedded implementation, existing-store migration/upgrade, backup/restore/crash recovery, dependency/license/package 및 성능 검증이 추가 필요하다. 이월을 승인하면 roadmap/status 문구를 명시적으로 조정해야 한다. 이 task는 권고 완료이며 전체 plan은 DOC-09 user decision 전 미완료다.
