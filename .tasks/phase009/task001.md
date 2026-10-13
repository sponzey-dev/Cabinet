# 작업 001: P1 후보 측정 evidence 계약
Status: Completed

## 목표와 범위

- [x] candidate measurement가 sample/warm-up/environment/consumer boundary와 first/deep/concurrent 구분을 빠뜨리면 fail-closed한다.
- [x] P0 local/shared fixture를 같은 typed evidence로 매핑하되 production engine/composition은 바꾸지 않는다.
- 제외: FTS5/Tantivy dependency 추가, 실제 후보 선택, search projection 구현.

## 방법 선택

- 현재 순간: `KnowledgeSearchEvidence`와 P0 mapper는 p95·query path만 보유하여 P1 비교의 재현 조건을 검증하지 못한다.
- 대상 언어·실행 단위: Rust `cabinet-core` pure policy와 `cabinet-platform` typed mapper/tests.
- 지배적 위험: descriptor-only 또는 release 경계가 다른 수치를 measured candidate evidence로 오인하는 것.
- 선택한 방법론·패턴: TDD, immutable value object와 fail-closed validation; platform mapper가 core policy를 조립한다.
- 검증 근거·종료 기준: core/platform focused tests가 누락·불일치 조건을 거부하고 complete local/shared typed evidence를 수용한다.

## 검증

- [x] RED: 누락된 sample/warm-up/environment/boundary와 scenario coverage를 거부하는 test.
- [x] GREEN: 최소 typed measurement/evidence validation과 platform mapping.
- [x] REFACTOR: fixture helper로 local/shared protocol 중복을 제한하고 focused test 재실행.
- [x] DOCS: `crates/cabinet-core/src/source.md`, `crates/cabinet-platform/src/source.md` 갱신.
- [x] REVIEW: public evidence가 engine/query/body/path를 보유하지 않고 core가 runner/engine I/O를 소유하지 않음을 확인.

## 결과

- 변경: `KnowledgeSearchMeasurementProtocol`과 12개 required scenario를 core policy 및 platform mapper에 추가.
- 테스트: `cargo test -p cabinet-core --test performance_tests` -> PASS (11); `cargo test -p cabinet-platform --test p0_benchmark_evidence_adapter_tests` -> PASS (3).
- 문서: source indexes 완료.
- 위험/다음: protocol은 후보 실행 결과가 아니다. 다음 task에서 deterministic realistic corpus와 candidate runner를 추가한다.
