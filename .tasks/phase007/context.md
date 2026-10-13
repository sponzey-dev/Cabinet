# 개발 루프 컨텍스트
Plan-SHA256: 1a49c4682dfc34aceb518b833edc24e7dd46167e6a2467e458b7dc98849e519a
Agents-SHA256: 8c6873ce3a1c3df72cb1b399e488bb59d3358a1d015f7c35e168e4dcfc8a8fa9
목표: Obsidian형 공통 Graph/node viewer를 macOS 로컬 앱의 모든 topology surface에 일관되게 구현하고 검증한다.
현재 단계: Completed
다음 우선순위: 없음. 새 제품 목표는 별도 활성 plan에서 정의한다.
인수 기준:
- time-lapse는 authoritative creation order와 deterministic tie-break를 사용한다.
- timeline은 Idle, Playing, Paused, Completed, Cancelled, Disposed 전이를 검증한다.
- timeline은 document, relation, preference를 수정하지 않는다.
- 1k/5k/10k query/layout/interaction/resize/memory/disposal evidence가 현재 source fingerprint에서 완전하다.
- Graph, Document, Home route 반복과 resize에서 resource leak, blank stage, position jump, freeze가 없다.
- Graph query는 정상 index에서 p95 300ms 목표를 충족한다.
- internal ID, path, cursor, document body가 UI, accessibility tree, log에 노출되지 않는다.
- desktop Node/Rust 회귀, asset build와 packaged macOS 자동·수동 gate가 통과한다.
- PROJECT, README, ROADMAP, AGENTS와 requirement evidence가 실제 상태와 일치한다.
적용 규칙:
- Layered/Clean Architecture 의존 방향과 port/adapter 경계를 유지한다.
- 외부 I/O와 환경 접근은 경계에만 두고 runtime 설정을 재조회하지 않는다.
- 실패 테스트, 최소 구현, 정리 순서의 TDD를 지킨다.
- 생성 시각이 없으면 UI에서 파일 시각이나 현재 시각으로 추정하지 않는다.
- 복잡한 timeline 흐름은 pure state machine으로 구현한다.
- Product/Field Debug/Development Log를 분리하고 원문과 내부 식별자를 기록하지 않는다.
- 현재 범위는 macOS 개인 로컬 앱이며 서버/SaaS/다중 사용자는 제외한다.
- Graph 설정과 timeline은 current document data를 변경하지 않는다.
문서 계약:
- 주요 Graph 동작/아키텍처 변경 시 PROJECT.md와 README.md를 동기화한다.
- 최종 gate에서 ROADMAP.md, AGENTS.md, requirement evidence를 실제 증거와 동기화한다.
미확정:
- legacy current document의 생성 시각은 unknown으로 유지하고 별도 검증된 backfill 없이는 추정하지 않는다.
- Windows/Linux 인증과 Web/iOS/Android, 서버/SaaS/다중 사용자 범위는 사용자 명시 요구 전까지 deferred_future다.
완료 증거:
- source `50773918e276b122876e988a26f8cca0325bc7869f3189df30997cb428d69150`, app `0e9e90ea00a45559a7a2bcb73203688ff6605bd66c612b38081ea098001b02f0`.
- desktop 925/925, Rust 두 범위 전체, asset/release build, packaged initial/restart/scale가 통과했다.
- 실제 release 앱의 pointer, keyboard, context, drag, settings, resize, route와 restart preference 복원이 통과했다.
