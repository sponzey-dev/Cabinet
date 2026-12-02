# 작업 014: Local P0 Fixture Materializer
Status: Completed

## 목표와 범위
- [x] existing local platform benchmark fixture가 local-10k descriptor를 통해 deterministic record composition을 소비하도록 adapter-level materializer seam을 정의한다.
- [x] materializer가 current personal-local fixture만 실제 benchmark candidate로 표시하고 shared-100k는 deferred evidence로 남기는 test를 추가한다.
- 제외: shared 100k full execution, search engine replacement, production performance claim과 server/MCP runtime.

## 방법 선택
- 현재 순간: platform benchmark가 자체 constants와 title/body generation을 직접 소유하며 task013 descriptor를 소비하지 않는다.
- 대상 언어·실행 단위: Rust, cabinet-platform fixture adapter/helper and focused test.
- 지배적 위험: existing benchmark behavior를 깨거나 shared corpus를 current release benchmark로 오인하는 것.
- 선택한 방법론·패턴: TDD, adapter mapper from core descriptor to test-only local fixture record; existing query paths retained.
- 검증 근거·종료 기준: descriptor-driven local seed behavior와 shared deferral classification이 test에서 관찰된다.

## 검증
- [x] RED: platform fixture mapper/use API 부재를 확인했다.
- [x] GREEN: minimal local-only mapper and focused test passed.
- [x] REFACTOR: existing benchmark constants와 P0 fixture policy 책임을 분리했다.
- [x] DOCS: platform source index and declaration docs를 동기화했다.
- [x] REVIEW: filesystem only in platform adapter, no release overclaim/logged content, prior benchmark regression을 확인했다.

## 결과
- 변경: local fixture materializer와 phase012 benchmark descriptor seeding을 추가했다.
- 테스트: focused 2, `cargo test -p cabinet-platform --locked --offline` PASS, benchmark binary check PASS, `git diff --check` PASS.
- 문서: platform source index와 declaration comments 동기화 완료.
- 위험/다음: local 10k run output을 structured P0 evidence로 검증하는 task가 남았다.
