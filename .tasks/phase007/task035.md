# Task 035. Authoritative Tag Node Toggle
Status: Completed

## 목표와 범위
- [x] current DTO tags를 Global/Local의 non-navigable tag node와 relation으로 표시한다.
- [x] mode별 `태그 노드` 설정을 영속 preference와 공통 panel에 연결한다.
- 제외: tag를 domain Graph projection에 저장, tag click 문서 변경, frontmatter tags.

## 현재 근거
- [x] Task 032의 tags는 current Markdown authority와 bounds를 가진다.
- [x] Task 033/034의 filter/group은 same tags와 common renderer를 사용한다.
- [x] 현재 renderer/node capability에는 tag kind와 preference toggle이 없다.

## 기능 단위
- [x] enabled일 때 동일 tag를 하나의 node로 deduplicate하고 document-tag edge를 결정적으로 만든다.
- [x] disabled일 때 source document/edge와 candidate count 의미를 변경하지 않는다.
- [x] tag node는 `#태그` safe label, non-navigable capability와 distinct kind color를 가진다.

## TDD
- [x] RED: duplicate/nested/empty tags, deterministic edge, disabled 결과 테스트를 실패시킨다.
- [x] RED: preference migration/roundtrip, Global/Local panel과 renderer kind 테스트를 실패시킨다.
- [x] GREEN: pure expansion, schema migration과 bounded renderer kind를 최소 구현한다.
- [x] REFACTOR: Global/Local이 같은 expansion/model builder를 사용한다.

## 아키텍처와 정책
- [x] tag node는 presentation adapter에서만 생성하고 canonical document/projection을 수정하지 않는다.
- [x] raw body/path/internal document ID를 label, accessibility 또는 로그에 노출하지 않는다.
- [x] toggle 변경은 deterministic topology change이며 stale layout generation을 폐기한다.

## 검증
- [x] tag expansion, preference, settings, renderer와 surface 테스트가 통과한다.
- [x] desktop asset build와 관련 Graph 회귀가 통과한다.
- [x] `git diff --check`와 ID/privacy 검토가 통과한다.

## 결과
- 변경: presentation-only tag projection, preference v5 migration, 공통 panel과 Sigma tag kind/color.
- 테스트: TS 관련 회귀 118/118, native preference 6/6, desktop asset build PASS.
- 문서: PROJECT.md, README.md, AGENTS.md에 authority/default/count 계약을 동기화했다.
- 위험/다음: Phase 5 완료. Phase 6의 label fade가 zoom 의미를 아직 반영하지 않는 gap을 다음 작업으로 넘긴다.
