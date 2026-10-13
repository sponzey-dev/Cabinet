# 작업 010: Canonical Graph 태그와 안전 쿼리
Status: Completed

## 목표와 범위
- [x] Graph 태그는 current document의 canonical Markdown만 parse하고 소문자·문서 순서 중복 제거·최대 64개·태그당 96자 한계를 유지한다.
- [x] code block, inline code, Markdown link와 숫자 전용 값은 tag metadata에서 제외되고 malformed transport input은 fail-closed 한다.
- [x] Graph visual filter와 group query가 동일한 pure safe-query parser/matcher를 사용하고 `tag:<tag>` exact/hierarchy 일치를 일관되게 적용한다.
- 포함: REQ-09 bounded canonical tag extraction, Local/Global tag parity, safe visual filter/group query matching and transport validation.
- 제외: tag-node mode preference, label fade/force preference, layout, Canvas, UI redesign, external taxonomy and real user documents.

## 방법 선택
- 현재 순간: Task 009 confirmed graph authority/filter; Task 010 isolates metadata parsing and presentation query semantics before preference work.
- 대상 언어·실행 단위: Rust current-Markdown parser/tag projection/transport adapters and TypeScript pure safe-query matcher/filter/group contract.
- 지배적 위험: tags inferred from rendered DOM/stale projections, malformed queries matching unintended documents, inconsistent matcher between filter and group, unbounded metadata.
- 선택한 방법론·패턴: inspect owning parser/query source and exact tests first; use RED→GREEN→REFACTOR only for uncovered contracts, no Graph rendering redesign.
- 검증 근거·종료 기준: parser exclusions/normalization/limits, safe query syntax/fail-closed behavior, exact/hierarchical tag matching, transport bounds and Local/Global parity; sync source indexes and PROJECT REQ-09.

## 검증
- [x] BASELINE: parser/tag transport/safe-query owners and test identities inspected.
- [x] GREEN: usecase link projection 4/4, adapter Markdown parser 6/6, Tauri Global/Local/preferences 18/18, desktop filter/group/transport 13/13 passed.
- [x] REFACTOR: no behavior-preserving cleanup was required; no production behavior changed.
- [x] DOCS: owning source/test indexes and PROJECT REQ-09 synchronized.
- [x] REVIEW: one shared matcher, canonical Markdown only, bounded/fail-closed tags and no identity/path/body query leakage; `git diff --check` is recorded in active state.

## 결과
- 변경: 2026-10-02 current-source tag/query behavior was green. No production behavior or test code changed.
- 테스트: 41/41 focused cases — usecase 4, adapter 6, Tauri 18, desktop TypeScript 13. Local/Global tag parity and malformed/unbounded transport rejection passed.
- 문서: usecase/adapter/Tauri/desktop source indexes and PROJECT REQ-09 synchronized. No package receipt.
- 위험/다음: tag-node preference, label fade/force presentation-only mapping, and Canvas remain in Phase 5; Task 011 isolates opt-in tag-node preference/projection.
