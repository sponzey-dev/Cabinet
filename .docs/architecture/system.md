# 시스템 구조와 리소스

목적: 현재 배포 구성·모듈 책임·데이터 소유권과 리소스 교체 절차를 소유한다. [제품 범위](../product/overview.md), [DOC-09](../decisions/product-direction.md), [데이터 정책](../policies/data-lifecycle.md), [AGENTS](../../AGENTS.md)를 적용한다.

## 현재 실행 구성

설치 앱은 React/TypeScript presentation과 Tauri 2 macOS shell, Rust usecase/adapter를 같은 개인용 제품으로 조립한다. 일반 문서 작업에 별도 서버를 요구하지 않는다. 기존 opt-in REST만 desktop-owned loopback 접근을 제공한다. 개발용 Web preview·server crate 존재가 별도 Web/SaaS 제품을 뜻하지 않는다.

```text
React route / Milkdown / source modal / Graph / Canvas
  -> desktop command/query adapter (Tauri boundary)
  -> UseCase -> Domain
             -> Port <- file store / asset store / FTS5 / clock / platform adapter

composition root: 검증된 immutable config + port 구현을 주입
```

| 위치 | 책임·의존 방향 |
| --- | --- |
| [cabinet-domain](../../crates/cabinet-domain/src/source.md) | 엔티티·값·상태 전이. 프레임워크/파일/DB/환경에 의존하지 않음 |
| [cabinet-ports](../../crates/cabinet-ports/src/source.md) | 소비자 중심 저장·parser·projection·clock 등 추상 계약. vendor 타입 비노출 |
| [cabinet-usecases](../../crates/cabinet-usecases/src/source.md) | command/query DTO, domain과 port 조합. UI/HTTP 객체·구체 repository 직접 사용 금지 |
| [cabinet-core](../../crates/cabinet-core/src/source.md) | 기존 core 공개 조합 경계. 새 비즈니스 규칙을 우회 배치하지 않음 |
| [cabinet-adapters](../../crates/cabinet-adapters/src/source.md) | 파일 저장·mapper·parser 등 port 구현. I/O와 domain 의사결정 분리 |
| [cabinet-platform](../../crates/cabinet-platform/src/source.md) | 로컬 runtime 조립·FTS5 및 플랫폼 접근 경계 |
| [cabinet-server](../../crates/cabinet-server/src/source.md) | 기존 protocol/REST·명시 config 조립. 현재 제품에서 원격 서버 자동 활성화 금지 |
| [desktop UI](../../apps/desktop/src/source.md) | shared shell·presentation state·editor/topology adapter. domain 정책 재구현 금지 |
| [Tauri shell](../../apps/desktop/src-tauri/src/source.md) | bootstrap·native DTO·창/단축키/파일 선택 등 macOS adapter. 플랫폼 차이를 내부 core에 누출하지 않음 |
| [scripts](../../scripts/source.md) | 개발 build/probe/notice. 설치 앱의 사용자 runtime 의존과 별개 |

새 adapter도 같은 usecase 계약을 사용한다. macOS 설정이나 Tauri/Milkdown/ProseMirror 타입을 domain/usecase/port의 저장 모델로 가져오지 않는다.

## 데이터 소유권과 흐름

| 데이터 | authority | 읽기/쓰기 경계 |
| --- | --- | --- |
| 문서 내용·제목 | canonical Markdown source, 첫 물리적 줄 파생 제목 | 저장/복원 usecase가 version/current를 동기화. editor는 presentation |
| 현재 문서 | current catalog/projection + 검증된 exact pointer/version | current query 별도. history만 남았다고 current로 재노출하지 않음 |
| 과거 이력 | file-backed LocalVersionStore의 immutable version | 별도 paged history/version query. DOC-09에 따라 Git 전환 없음 |
| 첨부 | content-addressed object·metadata·stable identity·association | 별도 유스케이스와 root-scoped guard, D1 실제 current 참조 확인 |
| 검색 | bundled SQLite/FTS5 projection | canonical write 뒤 publication/recovery. 본문 전체 스캔으로 정상 검색 대체 금지 |
| 링크/Graph | current catalog의 문서 + current relation projection | parser port의 current metadata 사용. stale/deleted node 제거 |
| Canvas | durable revision store의 node/edge/geometry/viewport와 보관 상태 | current Canvas 참조가 D1에 참여. presentation event를 불필요한 write로 만들지 않음 |
| Inbox·최근 문서 | durable capture/handoff와 root-owned current recent | route 선택이나 임시 검색 결과로 recent 재계산 금지 |
| backup | current/history·assets·Canvas를 포함하는 기존 bundle | 별도 복구 대상에서 검증 후 readback. 기존 backup은 원본 삭제와 함께 수정하지 않음 |

mutation은 expected version/operation/guard를 검증하고 write를 요청한다. 실패 시 journal·typed state로 노출하며 UI는 성공 전 current selection을 지우지 않는다. 상태별 순서와 불변식은 [문서](../domains/documents/contract.md)·[첨부](../domains/assets/contract.md) 계약과 데이터 정책이 소유한다.

설정은 bootstrap에서 한 번 읽어 검증한 불변 객체로 주입한다. 개인 기본 경로와 store/index는 최초 실행 시 자동 초기화한다. 런타임 중 환경 재조회/변경·전역 singleton·기본 동작을 위한 수동 env 편집은 금지한다. 실제 개인 데이터 위치나 .env 비밀값을 기획 문서에 옮기지 않는다.

## 기존 리소스 재사용과 교체

이 절은 다음 실행의 절차이며 이번 문서 작업에서 생성·교체·삭제하지 않았다.

| 리소스/대상 | 재사용 기준 | 교체·정리 조건 |
| --- | --- | --- |
| target/debug, target/release | 동일 개발 target/profile의 incremental cache | GUI와 Cargo 성능 측정 중첩 금지. 다른 프로젝트 process/cache 종료·정리 금지 |
| target/aarch64-apple-darwin/release | arm64 release의 기존 cache와 고정 bundle 경로 | source/lockfile/설정·receipt identity 확인 후 사용. 문서 변경만으로 새 artifact 통과 주장 금지 |
| apps/desktop/dist | 기존 UI 생성 위치 | 승인된 실행에서 같은 위치 갱신. 검증된 최신만 유지 |
| arm64 .app/.dmg | 아래 고정 경로 | 새 버전 build·DMG 내부 앱 identity·readback 확인 전 마지막 정상본 보존 |
| synthetic profile·fault fixture | 기존 runner가 명시적으로 소유한 격리 경로 | 성공 후 exact owned 경로만 정리. 실패 보존은 대상·사유·사용자 확인·해소 조건·정리 시점 기록 |
| 실제 개인 workspace·backup | 검증용으로 자동 사용하지 않음 | 이동·삭제·fault injection 금지. 별도 명시 요청 필요 |
| Docker | 현재 개인 앱 runtime에 불필요 | 이번 계획에서 새 환경 생성·host-wide prune 없음 |

고정 실행 산출물:

- `target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app`
- `target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg`

같은 target/profile의 app을 날짜별 복사로 누적하지 않는다. 기존 build runner의 transaction은 `.unsigned-release-previous`에 마지막 정상 산출물을 일시 보존하고, 새 build·실제 DMG identity/readback 성공 뒤 교체를 확정하며 이전본/staging을 정리한다. 실패하면 정상본을 복구한다. DMG detach 실패 시 mounted tree에 재귀 삭제를 실행하지 않는다. debug/release/다른 target은 서로 다른 개발 용도이며 무조건 중복 취급하지 않는다.

기존 receipt·로그는 실행 파일 복제물이 아니며 증거로 유지한다. 불가피한 이전 실행 파일 보존은 사용자 확인, 정확한 대상·사유·해소 조건·정리 시점을 기록해야 한다. 검증되지 않은 새 버전을 “최신”이라는 이유만으로 정상본 대신 남기지 않는다.

[실사용 계획](../plans/macos-personal-readiness.md)은 실행 전 identity와 소유권 점검을 요구한다. 문서 이관으로 source fingerprint가 달라질 수 있으므로 Oct13 receipt와 현재 worktree의 일치를 가정하지 않는다.
