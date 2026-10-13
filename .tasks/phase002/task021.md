# Task 021. 표준 Markdown 외부 링크 graph projection

## 1. Task Purpose

- [x] Markdown 외부 링크를 표준 parser event로 추출하고 authoritative graph에 external node/edge로 반영한다.
- [x] `.tasks/plan.md` Phase 4 relation writer input audit의 Markdown/external reference 누락을 해결한다.
- [x] 완료 후 실제 document revision 저장과 projection worker를 거친 외부 링크가 local/global query에 안전한 host label로 나타난다.

## 2. Current Context

- [x] 현재 parser port는 heading, Wikilink, asset reference만 표현한다.
- [x] adapter는 문자열 검색으로 custom Wikilink/asset 문법을 처리하며 CommonMark link event를 처리하지 않는다.
- [x] graph writer는 document link와 attachment edge만 생성한다.
- [x] dependency gate에서 pulldown-cmark와 comrak을 비교했고 event/offset만 필요한 현재 범위에는 pulldown-cmark가 더 작다.

## 3. Scope

### Included

- [x] 기술 결정 기록과 version-pinned parser dependency를 추가한다.
- [x] parser-neutral `ParsedExternalLink` port contract와 local adapter를 구현한다.
- [x] graph writer가 external node/edge를 생성하고 실제 save/projection/query로 검증한다.

### Excluded

- [x] relative Markdown link의 document resolution은 별도 태스크로 넘긴다.
- [x] canvas relation projection은 별도 태스크로 넘긴다.
- [x] Markdown HTML 렌더링 교체는 하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] dependency는 adapter crate에만 존재하고 domain/usecase/port public type에 누출되지 않는다.
- [x] MIT license, pinned version, 대안, rollback 절차를 기록한다.
- [x] 외부 runtime 서비스나 사용자 설정을 요구하지 않는다.

### Functional Unit 2

- [x] parser input은 `DocumentBody`, output은 target/label/source range를 가진 neutral external link다.
- [x] `http`, `https`, `mailto`만 external reference로 분류하고 code block/link-like text는 제외한다.
- [x] malformed/empty target은 graph data로 전달하지 않는다.

### Functional Unit 3

- [x] graph writer는 external node와 `ExternalReference` edge를 deterministic identity로 생성한다.
- [x] duplicate target은 node 하나를 공유하되 source occurrence별 edge를 유지한다.
- [x] query display는 credential/path/query가 아닌 safe host label만 노출한다.

## 5. Architecture Notes

- [x] parser crate는 infrastructure adapter에 격리한다.
- [x] port는 crate-neutral value object만 노출한다.
- [x] writer는 parsed data만 소비하고 Markdown 문법을 다시 파싱하지 않는다.
- [x] durable graph schema와 renderer DTO는 변경하지 않는다.

## 6. Configuration Rules

- [x] 새 환경 변수나 외부 설정 파일을 추가하지 않는다.
- [x] parser option은 adapter 생성 시 고정된 안전 기본값을 사용한다.
- [x] runtime 중 설정 변경을 허용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] URL 원문을 기록하지 않는다.

### Field Debug Log

- [x] 필요 시 external relation count만 허용하고 target/label은 기록하지 않는다.

### Development Log

- [x] parser fixture는 테스트 assertion에만 둔다.

## 8. State Machine Requirements

- [x] parsing과 projection write는 기존 projection work 상태머신을 사용하며 새 상태머신은 필요하지 않다.

## 9. TDD Plan

- [x] standard Markdown external link/code block/malformed fixture 테스트를 먼저 작성한다.
- [x] writer fake-port 테스트에서 external node/edge를 먼저 요구한다.
- [x] 실제 document save -> worker -> local/global query 통합 테스트를 작성한다.
- [x] 기존 heading/Wikilink/asset parser와 graph tests를 회귀 실행한다.

## 10. Implementation Checklist

- [x] 기술 결정 기록과 dependency를 추가한다.
- [x] port value object와 adapter parser를 구현한다.
- [x] graph writer에 external relation을 추가한다.
- [x] targeted/regression tests를 실행한다.
- [x] 형식 검사와 `git diff --check`를 실행한다.

## 11. Validation Checklist

- [x] external relation은 authoritative current revision에서만 생성된다.
- [x] edge endpoint는 모두 반환 graph node에 존재한다.
- [x] URL credential/query/path가 표시 label에 노출되지 않는다.
- [x] parser dependency가 adapter 밖으로 누출되지 않는다.
- [x] 환경/로그/상태 정책을 위반하지 않는다.

## 12. Completion Report

- [x] `TECHNICAL_DECISIONS.md` TD-001에 `pulldown-cmark 0.13.4` 선택, MIT license, adapter 격리, 대안과 rollback을 기록했다. `ParsedExternalLink`, local parser event adapter, `ExternalReference` graph writer 및 실제 desktop save/projection/query 통합 테스트를 추가했다.
- [x] 최초 실패 테스트는 `ParsedMarkdown::external_links` 부재로 컴파일 실패했고 최소 구현 후 parser 3개, writer 4개, projection runtime 4개, local graph 5개, global graph 3개 테스트가 통과했다. 변경 Rust 파일의 `rustfmt`와 `git diff --check`도 통과했다.
- [x] relative Markdown link resolution과 canvas relation provenance는 아직 authoritative graph에 연결되지 않았으므로 후속 태스크로 유지한다.

## 13. Next Task Decision Hook

- [x] Phase 4 relation provenance의 다음 누락을 대조했다.
- [x] 다음 태스크를 `task022.md`로 생성한다.

## 14. Stop Conditions

- [ ] license 또는 Rust version이 현재 배포와 호환되지 않는다.
- [ ] parser가 source range와 안전한 link event를 제공하지 않는다.
- [ ] dependency가 core boundary를 침범해야만 구현 가능하다.
