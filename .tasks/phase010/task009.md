# 작업 009: Capture document commit과 projection handoff 경계
Status: Completed

## 목표와 범위
- [x] canonical Markdown current document commit, durable projection handoff, canonical readback의 consumer-owned port 계약을 정의한다.
- [x] body boundary, typed failure와 verified-readback 요구를 RED/GREEN으로 증명한다.
- 제외: local adapter wiring, UI/native host, performance/release evidence.

## 방법 선택
- 현재 순간: facts/metadata/lifecycle contracts는 있으나 기존 document revision runtime과 P1 projection을 CaptureNote가 호출할 boundary가 없다.
- 대상 언어·실행 단위: Rust `cabinet-ports`, `cabinet-usecases` contract tests.
- 지배적 위험: 별도 note body 저장 모델을 만들거나 search visibility를 300ms save success의 blocking 조건으로 만드는 것.
- 선택한 방법론·패턴: TDD, canonical `DocumentBody` request와 separate handoff/readback ports.
- 검증 근거·종료 기준: focused contract test가 body authority, handoff failure, canonical metadata/readback 분리를 증명한다.

## 검증
- [x] RED: capture execution port module 부재로 focused test import compile 실패를 확인했다.
- [x] GREEN: canonical body commit, handoff, readback typed contract와 2개 focused test를 통과했다.
- [x] REFACTOR: existing `DocumentBody`, document identity와 version identity를 재사용했다.
- [x] DOCS: ports source.md를 동기화했다.
- [x] REVIEW: FTS engine, filesystem, Tauri, raw body logging field가 없다.

## 결과
- 변경: capture execution ports, contract test와 source index.
- 테스트: `cargo test -p cabinet-ports --test capture_note_execution_contract_tests --locked --offline` -> PASS (2).
- 문서: ports source index 완료.
- 위험/다음: task010에서 lifecycle state와 commit/metadata/handoff/readback을 CaptureNote usecase로 조정한다.
