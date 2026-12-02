# Task 022. 상대 Markdown 문서 링크 해석과 graph projection

## 1. Task Purpose

- [x] 표준 Markdown 상대 링크를 현재 문서 관계로 해석해 Wikilink와 동일한 document/unresolved graph 경로에 연결한다.
- [x] `.tasks/plan.md` Phase 4의 Markdown link writer input 누락을 해소한다.
- [x] 완료 후 실제 저장된 `[제목](../folder/note.md)`가 현재 문서 경로를 기준으로 대상 문서를 찾고 local/global graph에 나타난다.

## 2. Current Context

- [x] Task 021에서 표준 Markdown parser event와 source range 기반 외부 링크 추출을 추가했다.
- [x] 현재 `DocumentLinkTargetResolver`는 문자열 target만 받으며 source document path를 받지 않는다.
- [x] authoring current repository는 document metadata path를 보유한다.
- [x] 상대 링크를 제목 slug처럼 해석하면 동일 filename/다른 folder에서 잘못 연결될 수 있다.

## 3. Scope

### Included

- [x] parser-neutral relative Markdown link value object와 정확한 source range를 추가한다.
- [x] source document path를 명시적으로 받아 relative target을 정규화하는 resolver port/usecase 경계를 추가한다.
- [x] 실제 save/projection/restart에서 resolved 및 unresolved 상대 링크를 검증한다.

### Excluded

- [x] absolute filesystem path, `file:` URL, workspace 밖 `..` traversal은 지원하지 않는다.
- [x] heading fragment의 section-level graph node는 만들지 않는다.
- [x] canvas relation projection은 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 입력은 CommonMark link event의 target/label/source range이고 출력은 relative document reference다.
- [x] `.md` target과 optional `#fragment`를 인식하며 query, control character, absolute path는 거부한다.
- [x] code block과 image target은 문서 관계로 해석하지 않는다.

### Functional Unit 2

- [x] 입력은 workspace, source document identity/path, relative target이고 출력은 resolved document 또는 sanitized unresolved target이다.
- [x] `.`/`..` segment를 정규화하되 workspace root 이탈은 stable invalid-input으로 거부한다.
- [x] 동일 filename이 여러 folder에 있어도 normalized path가 정확히 일치하는 문서만 선택한다.

### Functional Unit 3

- [x] graph writer는 resolved 상대 링크를 document node, 미해결 링크를 unresolved node로 만든다.
- [x] link/backlink projection과 graph projection이 같은 resolution 결과를 사용한다.
- [x] 실제 저장, projection worker, restart 후 local/global 결과가 일치한다.

## 5. Architecture Notes

- [x] CommonMark parsing은 adapter에만 남기고 port에는 neutral value object만 노출한다.
- [x] path normalization 정책은 resolver adapter의 순수 helper로 두고 filesystem API를 호출하지 않는다.
- [x] current document metadata 조회는 durable catalog port 구현 뒤에서 수행한다.
- [x] writer가 DB row, filesystem path API, UI route를 직접 받지 않게 한다.
- [x] 기존 Wikilink title resolver 동작은 호환성을 유지한다.

## 6. Configuration Rules

- [x] 새 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] 허용 scheme/extension과 traversal 정책은 생성 시 검증된 불변 policy로 전달한다.
- [x] runtime 중 정책 변경이나 환경 재조회를 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 정상 link resolution 로그는 추가하지 않는다.
- [x] 원문 path, title, target을 기록하지 않는다.

### Field Debug Log

- [x] 필요 시 resolved/unresolved/invalid count만 허용하며 원문 target은 금지한다.

### Development Log

- [x] fixture target은 테스트 assertion에만 둔다.

## 8. State Machine Requirements

- [x] 기존 projection work 상태머신을 재사용하고 별도 상태머신은 만들지 않는다.
- [x] path resolution은 입력에 대해 결정적인 순수 결과여야 한다.

## 9. TDD Plan

- [x] parser test에 sibling, parent, fragment, code, image, traversal target을 먼저 추가한다.
- [x] resolver test에 duplicate filename, exact normalized path, missing target, workspace escape를 먼저 추가한다.
- [x] writer fake-port test에서 relative resolved/unresolved edge와 backlink를 먼저 요구한다.
- [x] desktop save/projection/restart 통합 테스트를 추가한다.
- [x] Wikilink, external link, attachment graph 회귀를 실행한다.

## 10. Implementation Checklist

- [x] 실패하는 parser/resolver/writer 테스트를 확인한다.
- [x] neutral port contract와 path policy를 최소 구현한다.
- [x] adapter resolver와 graph/link writer를 연결한다.
- [x] 실제 runtime 통합 테스트를 통과시킨다.
- [x] 형식 검사와 `git diff --check`를 실행한다.

## 11. Validation Checklist

- [x] 상대 링크는 source document path를 기준으로만 해석된다.
- [x] workspace root를 벗어나는 target은 target lookup 전에 거부된다.
- [x] current revision만 graph/link projection을 갱신한다.
- [x] edge endpoint가 반환 node 집합에 존재한다.
- [x] 내부 path와 document ID가 표시 label로 노출되지 않는다.
- [x] parser dependency와 filesystem 접근이 inner layer에 누출되지 않는다.

## 12. Completion Report

- [x] `ParsedDocumentLink`, source-aware `resolve_relative`, durable catalog path normalization, graph/link writer 연결 및 desktop save/projection/restart 통합 fixture를 추가했다.
- [x] 최초 테스트는 새 value object와 trait method 부재로 실패했고, parser 4개, catalog 5개, writer 4개, projection runtime 5개, local graph 5개, global graph 3개 테스트가 통과했다. 변경 파일 rustfmt와 `git diff --check`도 통과했다.
- [x] fragment는 document 관계 identity에서 제외하고 원문 source range에만 유지했다. Canvas relation provenance는 다음 태스크로 남긴다.

## 13. Next Task Decision Hook

- [x] Phase 4 writer input audit에서 canvas relation만 남았는지 확인했다.
- [x] `task023.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] 현재 repository port로 source path 또는 path-exact lookup을 안전하게 제공할 수 없다.
- [ ] path identity 규칙이 PROJECT 문서와 충돌한다.
- [ ] 테스트 환경 없이 플랫폼별 path 동작을 추정해야 한다.
