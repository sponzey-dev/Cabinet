# 작업 003: Inbox metadata status와 revision 계약
Status: Completed

## 목표와 범위
- [x] document-linked Inbox metadata의 pending/processed status와 expected revision domain 계약을 정의한다.
- [x] stale completion과 repeated completion이 Markdown/history 변경 없이 결정적으로 처리됨을 RED/GREEN으로 증명한다.
- 제외: durable repository adapter, Inbox list query, document deletion fan-out.

## 방법 선택
- 현재 순간: immutable capture facts와 journal claim은 있으나 Inbox state/revision value가 없다.
- 대상 언어·실행 단위: Rust `cabinet-domain`과 focused unit tests.
- 지배적 위험: Inbox completion이 title/body/frontmatter를 바꾸거나 stale request가 최신 상태를 덮는 것.
- 선택한 방법론·패턴: TDD, immutable metadata value와 compare-and-transition rule.
- 검증 근거·종료 기준: pending→processed, stale conflict, same-revision replay를 검증하는 domain test가 통과한다.

## 검증
- [x] RED: Inbox metadata/revision public type 부재로 focused test import compile 실패를 확인했다.
- [x] GREEN: metadata value와 expected-revision transition을 구현해 6개 focused test를 통과했다.
- [x] REFACTOR: immutable facts를 metadata가 참조하고 lifecycle state와 별도 transition을 유지했다.
- [x] DOCS: domain source.md의 capture boundary 설명을 갱신했다.
- [x] REVIEW: canonical Markdown/history mutation API와 raw body field가 없다.

## 결과
- 변경: capture Inbox metadata/revision value와 focused tests.
- 테스트: `cargo test -p cabinet-domain --test capture_note_tests --locked --offline` -> PASS (6).
- 문서: domain source index 완료.
- 위험/다음: task004에서 durable metadata repository와 CompleteInboxItem usecase를 정의한다.
