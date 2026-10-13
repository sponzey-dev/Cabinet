# 작업 082: Personal-Local REST JSON Argument Mapper
Status: Completed

## 목표와 범위

- [x] 다섯 exact REST route의 JSON/empty input을 common search/read/asset/related/recent port 값으로 안전하게 변환한다.
- [x] actor/workspace/scope/path/internal ID와 unknown field, wrong URI kind, malformed·unbounded input을 content-free invalid-request로 거부한다.
- 제외: usecase 실행, response/error HTTP serialization, credential/rate/audit, socket, UI.

## 방법 선택

- 현재 순간: MCP tool argument mapper는 있으나 MCP tool registry에 결합돼 있고 REST route/body boundary는 없다.
- 대상 언어·실행 단위: Rust `cabinet-server`의 I/O-free personal-local REST JSON argument adapter.
- 지배적 위험: REST payload가 trusted authority를 주입하거나 asset/document URI kind를 혼동하는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; closed five-operation selector와 port value object mapping, shared parser helper의 작은 재사용.
- 검증 근거·종료 기준: route별 valid input과 unknown/wrong-kind/Unicode/empty/malformed/limit failures가 storage·usecase callback 없이 결정적으로 끝난다.

## 검증

- [x] RED: REST argument mapper symbol 부재와 private route-operation boundary의 compile failure를 `personal_local_rest_arguments_tests`로 고정했다.
- [x] GREEN: closed request-to-port mapper를 최소 구현하고 focused tests를 통과시켰다.
- [x] REFACTOR: route selection을 existing allowlist operation으로 단일화하고 field/limit checks를 pure helper로 모았다.
- [x] DOCS: source index와 public local contract documentation을 동기화했다.
- [x] REVIEW: mapper는 `Value`를 보존하지 않고 authority/log/network/storage import 없이 typed port value 또는 content-free error만 반환한다.

## 결과

- 변경: public closed allowlist operation selector와 `PersonalLocalRestArguments` JSON-to-port mapper.
- 테스트: `cargo test -p cabinet-server --test personal_local_rest_arguments_tests --locked --offline --quiet` -> PASS (2).
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: safe usecase execution and REST response/error serialization remain separate.
