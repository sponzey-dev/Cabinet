# 작업 004: Knowledge Access Audit Contract
Status: Completed

## 목표와 범위
- [x] public knowledge 성공·거부·rate-limit·실패를 content-free로 기록할 access audit port와 안전한 record를 정의한다.
- [x] audit append 실패 시 successful knowledge payload를 공개하지 않는 application seam을 정의한다.
- 제외: durable audit storage, credential/token, REST/MCP mapper와 listener 구현

## 방법 선택
- 현재 순간: 기존 일반 audit 모델은 document target과 metadata를 다루며 P3의 protocol-neutral operation/outcome/count/latency-bucket 계약이 없다.
- 대상 언어·실행 단위: Rust ports/usecases public access policy contract
- 지배적 위험: query/body/title/URI/internal ID나 credential을 audit metadata로 남기는 것, 혹은 adapter에서 audit fail-closed 규칙을 중복하는 것
- 선택한 방법론·패턴: TDD safe immutable record/port → application guard seam → future durable adapter seam
- 검증 근거·종료 기준: 허용/거부/rate-limit/실패 안전 record, 민감 metadata 거부, audit failure가 success 공개 전에 fail-closed됨을 unit tests로 증명한다.

## 검증
- [x] RED: missing public knowledge access-audit contract test
- [x] GREEN: port와 safe value objects, audit failure mapping
- [x] REFACTOR: operation/outcome/count/latency bucket validation 정리
- [x] DOCS: ports/usecases source index 갱신
- [x] REVIEW: body/query/title/URI/token/path/internal ID와 generic audit DTO 비의존 확인

## 결과
- 변경: `knowledge_access_audit` port와 audit append usecase를 추가했다. 고정 operation/outcome, 최대 100 결과와 coarse latency bucket만 기록한다.
- 테스트: `cargo test -p cabinet-usecases --test record_knowledge_access_tests --locked --offline` -> PASS (3)
- 문서: ports/usecases source index 갱신
- 위험/다음: durable append adapter와 transport-level rate/concurrency decision이 필요하다.
