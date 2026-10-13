# Sponzey Cabinet

Sponzey Cabinet은 개인 사용자가 자신의 PC에 설치해 문서, 파일, 링크, Graph와 Canvas를 직접 소유하고 관리하는 로컬 우선 지식 관리 앱이다. 현재 제품 및 릴리스 검증 범위는 macOS 단일 사용자 데스크톱 앱이다. P0 common knowledge contract, P1 embedded FTS5 search core, P2 Quick Capture/Inbox와 opt-in personal-local REST v2 read/search를 구현·검증했다. MCP, 원격/shared 접근, write API, 서버 호스팅, SaaS와 실시간 협업은 현재 구현·릴리스 범위에 포함하지 않는다.

## Current State

2026-10-07 권장 보관 후 새 계획: 직전 활성 plan/state/task001~003 총 5개를 [phase029](.tasks/phase029/plan.md)에 이동했고 phase001~028과 소스 변경은 유지했다. [활성 계획](.tasks/plan.md)은 REQ-04의 남은 기능을 저장 경로 보호·알려진 실패 마감 → 삭제 runtime/중단 복구 → 기존 Assets 연결 → 같은 Mac 앱·성능·문서 인수 순서로 고정한다. D1을 유지하며 전체 writer gate 통과 전 삭제 action은 비활성이다. MCP·신규 API·타 컴퓨터·최종 RC는 제외한다.

현재 판정(2026-10-13): 개인 로컬 첨부 수명주기 계획 A1~A4를 완료했다. 저장 안전성은 task045, 삭제·복구/D1은 task046~049, 기존 Assets는 task050~054, 최신 실제 삭제 중단 UI 재시도·restart exact 저장 결과는 [task076](.tasks/task076.md)이 소유한다. [Task077](.tasks/task077.md)은 최종 문서/색인·전체TS·unsigned app/DMG receipt·공식5stage·actual WebView 규모·자원 정리와 요구별 증거 감사를 통과했다. Rust/storage unchanged 범위의 전체2677PASS(task069)와 조건별 성능(task057~067)을 구분해 승계하며 재실행하지 않은 과거 결과를 새 측정으로 주장하지 않는다. Source/app/DMG identity와 실제 조건은 [MVP_RELEASE](MVP_RELEASE.md)가 소유한다. 완료는 승인된 same-Mac 자동 범위이며 clean-machine·사람 GUI·production Keychain·서명/공개 RC·host 안정성 인증이 아니다. 이전 실패·phase001~029를 보존하고 MCP·신규 API·타 컴퓨터·유예 플랫폼을 자동 활성화하지 않는다.





현재 구현 기준은 `personal_local_macos_desktop`이다. 데스크톱 UI는 Home, Document, Graph, Canvas, Assets, Backup route를 하나의 workspace shell 안에서 전환한다. 좌측 하단 문서 바로가기는 route별 검색 결과나 현재 화면에 따라 바뀌지 않고, root에서 계산한 최근 문서 목록을 모든 route가 공유한다. 사용자가 Home에서 문서를 열었다가 다른 메뉴로 이동한 뒤 Document 메뉴로 돌아오면 검색 화면으로 점프하지 않고 마지막 작업 문서를 우선 유지해야 한다.

현재 macOS 개인 로컬 첨부 원본 삭제 계획은 기능·같은 Mac 인수·문서/자원 감사까지 완료했다. D1: current Document와 archived 포함 current Canvas 참조 0에서만 삭제하고 history·기존 backup/export를 보존한다. 원본 없는 restore는 BlockedMissingAssets no-write이며 이후 backup에 삭제 bytes를 포함하지 않는다. 요구 상태는 [PROJECT](PROJECT.md), artifact별 근거는 [MVP_RELEASE](MVP_RELEASE.md), 완료 범위/조건은 [계획](.tasks/plan.md)을 따른다. 별도 설치·수동 GUI·공개 릴리스/다음 제품 범위는 새로운 승인 전 자동 진행하지 않는다.

## P0 Foundation and P1 Direction

`PersonalLocalWorkspace`는 현재 구현·인증 대상이지 최종 설치 인증 완료 상태가 아니다. 외부 server/DB/search service·수동 설정 없는 설치를 목표로 한다. `SharedWorkspace`는 공통 계약을 가진 유예 목표다. MCP·remote/shared·LLM provider·multi-user·SaaS는 별도 승인과 evidence 전까지 유예한다.

## Core Document Experience

- Crepe-backed Milkdown WYSIWYG/Live Preview 단일 문서 surface와 CodeMirror 기반 `원문 편집` modal
- 저장 canonical form은 Markdown source이며 Crepe/Milkdown surface와 plain text editor는 같은 body state를 공유
- Markdown 첫 번째 물리적 줄에서 파생되는 문서 제목
- 문서 화면에서 파일 첨부, 문서별 첨부 목록, 미리보기/열기와 연결 해제
- 현재 문서 대 과거 version 및 과거 version 간 줄 단위 diff
- 복원 전 diff preview와 version conflict 방지
- 과거 snapshot으로 새 version을 생성하는 비파괴 복원
- Wikilink, Markdown link, backlink, 검색과 Graph projection
- current Markdown의 `#태그`, `#상위/하위`를 안전하게 정규화한 Graph 태그 metadata
- Global/Local Graph 검색창의 `tag:<태그>` exact·하위 태그 필터
- Global/Local Graph의 안전 검색식 기반 우선순위 그룹 색상
- Global/Local Graph의 authoritative 생성 시각 기반 시간순 보기, 일시정지·재개·초기화
- Global/Local별 `태그 노드` 표시 설정과 current Markdown 기반의 비탐색 `#태그` 관계
- 확대/축소에 따라 일반 라벨 밀도만 바꾸고 강조 라벨과 node 위치를 보존하는 `라벨 흐림` 설정
- 중앙 정렬, 반발력, 연결 강도와 연결 거리를 bounded ForceAtlas2 의미로 적용하는 mode별 물리 설정
- current 문서 전체를 기준으로 한 전역 지식 지도와 고아 문서/현재 문서 전용 필터
- Home에서 전역 current Graph의 최대 6개 항목을 공통 topology viewer로 보여주는 읽기 중심 요약 지도
- `[[` 입력 시 현재 workspace 전체의 첫 줄 파생 제목을 대상으로 최대 8개 문서를 추천하고 keyboard, pointer와 한글 IME 입력으로 안전하게 선택
- 문서, 첨부와 자유 배치 노드를 연결하고 hover/focus 관계 강조, 선택과 명시적 열기, 우클릭/`Shift+F10` 작업 메뉴를 제공하는 Canvas
- 문서 current/history, Asset과 Canvas를 포함하는 로컬 backup/restore
- route를 이동해도 좌측 사이드바의 문서 목록이 흔들리지 않는 공통 navigation shell

현재 편집기는 기본 화면에서 Crepe-backed Milkdown runtime을 mount해 Milkdown playground와 가까운 WYSIWYG/Live Preview 흐름을 제공한다. Markdown heading marker, table alignment row, wikilink/source marker와 raw HTML은 일반 사용자에게 직접 노출하지 않으며, toolbar 명령은 Crepe adapter의 Milkdown command dispatch를 우선 실행하고 command 처리 결과는 Markdown source export를 통해 같은 canonical body로 반영한다. 링크/첨부 참조는 안전한 presentation을 사용하고, code block, quote/callout, raw HTML 등 지원하지 않는 블록은 `원문에서 편집`으로 안내한다. CodeMirror `원문 편집` modal은 canonical Markdown의 별도 초안이다. `적용`할 때만 전체 source를 기존 문서 저장 경로에 넘기고, `취소` 또는 Escape는 문서를 바꾸지 않는다.

첨부 원본은 Markdown과 분리된 content-addressed asset store에 저장한다. 문서는 stable asset identity만 참조하며, 한 문서에서 연결을 해제해도 다른 문서나 Canvas의 참조가 남아 있으면 원본을 삭제하지 않는다.

복원은 기존 이력을 덮어쓰지 않는다. 사용자가 preview한 current version이 그대로일 때 대상 snapshot을 내용으로 하는 새 version을 만들고 current를 전환하므로, 복원 직전 상태도 계속 비교하거나 다시 복원할 수 있다. 내부 version ID, 파일 경로와 Git 용어는 일반 사용자 UI에 노출하지 않는다.

문서 완전 삭제는 저장 완료 문서에서 제목 기반 확인을 거친 current version을 guard로 사용한다. 삭제 성공 시 열린 문서를 빈 문서 화면으로 닫고 최근 문서, 좌측 문서 트리, Home, 검색, 링크와 Graph 삭제 작업을 동기화하지만, 과거 version history와 다른 곳에서 참조하는 asset 원본은 보존한다. 중간 fan-out 실패는 현재 문서를 유지한 `RecoveryRequired`로 남아 같은 요청으로 안전하게 재개된다.

문서 복원과 시작 복구는 workspace→문서 잠금 안에서 current/target 첨부·작업 범위를 다시 확인하고 보상·검증·후속 검색/Graph 전달까지 같은 권한을 유지합니다. 잠금 충돌·삭제 예약·필수 원본이나 과거 첨부 정보 누락은 성공으로 바꾸지 않으며 삭제된 문서를 남은 version pointer로 다시 노출하지 않습니다. 이 경계와 다른 저장 writer의 참여는 task045, 삭제/복구는 task046~049, 최신 앱 인수는 task074~077에서 검증했습니다. 상세 범위는 [개발 일정](SCHEDULE.md)과 [릴리스 증거](MVP_RELEASE.md)를 따릅니다.

문서 생성·저장·Quick Capture와 legacy 첨부 정리는 공통 workspace→문서 authority 및 exact version/Ready association 계약을 사용합니다. 저장 전 실패 재시도·old owner 보존·current/history 분리는 해당 계약 테스트와 전체 회귀에서 확인했고 최신 앱/restart도 자동 인수를 통과했습니다. 이는 실사용 데이터·수동 입력/IME·clean-machine 인증을 대신하지 않습니다.

## Run

macOS Tauri 개발 앱을 실행한다.

```sh
scripts/run_desktop_app.sh
```

일반 개발 실행 진입점은 데스크톱 앱이다. 아래 build/검증 도구는 개발자 경계이며 설치 앱의 runtime 요구사항이 아니다.

현재 실행·빌드 도구의 역할:

- `scripts/run_desktop_app.sh`: macOS Tauri 개발 앱 실행
- `scripts/build_desktop_assets.mjs`, `scripts/desktop_asset_builder.mjs`: 데스크톱 앱 실행 전 React/desktop asset 생성
- `scripts/run_web_app.mjs`: 개발용 web preview. 제품 릴리스 범위가 아니다.
- `scripts/build_unsigned_macos_release.mjs`: project-local Tauri의 fresh arm64 app/DMG 빌드와 read-only DMG identity 확인. `--receipt-file <새 JSON 경로>`는 검증된 digest receipt를 기록한다.
- `scripts/probe_unsigned_macos_package.mjs`: `--receipt <JSON 절대 경로> --app <.app 절대 경로> --dmg <.dmg 절대 경로>`로 기존 artifact의 UI initial/restart, 보존 시나리오 initial/restart, 별도 REST smoke와 identity를 재빌드 없이 확인한다.
- `scripts/run_unsigned_macos_rest_package_smoke.sh`: 현재는 매번 fresh build 뒤 REST를 검사한다. 기존 app 재사용 명령이 아니다.
- `scripts/third_party_notice_builder.mjs`: package 자체 원문과 `scripts/license-sources/manifest.json`의 package/version 고정 upstream 원문·표준 본문을 검증해 bundle notice 생성. 텍스트 출처·digest·npm identity/Cargo revision이 불일치하면 생성을 거부한다. 빌드 중 외부 조회는 없다.

표준 검증 명령은 wrapper 없이 직접 실행한다.
JS 전체 검증에는 개발 호스트의 headless Chrome/Chromium이 필요하다. 첨부 inspector 회귀는 먼저 생성한 `apps/desktop/dist/styles.css`를 실제 브라우저에서 검사하며, 브라우저가 없으면 성공으로 건너뛰지 않는다. 설치 앱의 runtime 의존성은 아니다.

```sh
node scripts/build_desktop_assets.mjs
node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/*.ts
cargo test -p cabinet-usecases --test document_diff_tests --locked --offline
cargo test --release -p cabinet-server --test personal_local_rest_local_10k_performance_tests --locked --offline -- --ignored --nocapture --test-threads=1
scripts/run_unsigned_macos_rest_package_smoke.sh
cargo test --workspace --locked --offline
```

2026-07-27의 `925/925` TypeScript, source fingerprint `50773918e276b122876e988a26f8cca0325bc7869f3189df30997cb428d69150`, app fingerprint `0e9e90ea00a45559a7a2bcb73203688ff6605bd66c612b38081ea098001b02f0`는 보존된 과거 release evidence이며 이후 변경된 source의 현재 fingerprint를 뜻하지 않는다.

과거 REST 검색 38ms·조회 14ms와 package enable/search/read/disable 결과는 당시 source의 근거다. 최신 전체 통과나 MCP/shared/서명·공개배포 인증으로 사용하지 않는다. 상세 명령·결과·receipt는 [릴리스 문서](MVP_RELEASE.md)에 모은다.

2026-07-27 UI/scale 및 실제 앱 입력 승인은 역사적 근거다. 과거 task020/task023/task024와 `.tasks/phase013/task027` receipt는 각 당시 source/app/DMG identity에만 귀속된다. 현재 Task 020 receipt와 5단계 same-receipt probe는 [MVP_RELEASE](MVP_RELEASE.md)에 기록했다. 다른 컴퓨터 설치, 사람 GUI, 실제 사용자 Keychain, signed/final RC 승인은 현재 범위에서 유예한다.

## Project Documents

- [PROJECT.md](PROJECT.md): 문서별 소유 역할, 제품 목표·기능 계약과 요구사항 상태
- [AGENTS.md](AGENTS.md): 아키텍처, TDD, 설정, 로그와 상태머신 규칙
- [ROADMAP.md](ROADMAP.md): 단계별 범위, 산출물과 완료 조건
- [SCHEDULE.md](SCHEDULE.md): 승인된 우선순위와 의존 순서·유예 범위
- [MVP_RELEASE.md](MVP_RELEASE.md): 현재 macOS 로컬 릴리스 범위와 검증 방법
- [TECHNICAL_DECISIONS.md](TECHNICAL_DECISIONS.md): 현재 및 역사적 기술 결정
- [RESEARCH.md](RESEARCH.md): 참고 제품과 OSS 조사 기록
- [MD-RESEARCH.md](MD-RESEARCH.md): Markdown 편집기 후보 조사와 당시 구현 기록
- [NATIVE-DEPENDENCY-GATE.md](NATIVE-DEPENDENCY-GATE.md): P2 quick-capture native dependency, license and least-privilege gate
- [LICENSE](LICENSE), [COMMERCIAL-LICENSE.md](COMMERCIAL-LICENSE.md): 배포 라이선스와 별도 서면 허가 경계

소스 탐색은 [desktop UI](apps/desktop/src/source.md), [desktop tests](apps/desktop/tests/source.md), [Tauri package](apps/desktop/src-tauri/source.md), [Tauri runtime](apps/desktop/src-tauri/src/source.md), [build scripts](scripts/source.md), [OpenAPI](contracts/openapi/source.md)에서 시작한다. Rust 계층은 [domain](crates/cabinet-domain/src/source.md), [ports](crates/cabinet-ports/src/source.md), [usecases](crates/cabinet-usecases/src/source.md), [core](crates/cabinet-core/src/source.md), [adapters](crates/cabinet-adapters/src/source.md), [platform](crates/cabinet-platform/src/source.md), [server](crates/cabinet-server/src/source.md) 인덱스를 사용한다. 인덱스는 코드·테스트 검증을 대체하지 않는다.

## Third-Party Libraries and Licenses

아래 목록은 현재 repository manifest에 직접 선언된 주요 외부 라이브러리 기준이다. 내부 workspace 패키지와 crate는 Sponzey Cabinet 프로젝트 코드다. 이 저장소의 오픈소스 배포는 최상단 [GPLv3 `LICENSE`](LICENSE)를 따르며 Cargo workspace metadata도 `GPL-3.0-only`로 일치한다. GPL과 다른 조건이 필요한 상용 사용·배포·통합은 저작권자와 별도 서면 상용 라이선스를 체결해야 한다. 저장소 자체는 상용 권리를 부여하지 않으며, 자세한 경계는 [COMMERCIAL-LICENSE.md](COMMERCIAL-LICENSE.md)를 따른다. 외부 배포 전에는 해당 배포물의 third-party 고지 범위를 검토해야 한다.

### JavaScript / TypeScript

| Library                         | Current resolved version | License           | Usage                                |
| ------------------------------- | ------------------------ | ----------------- | ------------------------------------ |
| `react`                         | `19.2.7`                 | MIT               | Desktop/Web UI rendering             |
| `react-dom`                     | `19.2.7`                 | MIT               | Desktop/Web DOM rendering            |
| `codemirror`                    | `6.0.2`                  | MIT               | Markdown source editing base package |
| `@codemirror/commands`          | `6.10.4`                 | MIT               | Editor commands                      |
| `@codemirror/lang-markdown`     | `6.5.0`                  | MIT               | Markdown language support            |
| `@codemirror/state`             | `6.7.0`                  | MIT               | Editor state model                   |
| `@codemirror/view`              | `6.43.2`                 | MIT               | Editor view rendering                |
| `@milkdown/core`                | `7.21.3`                 | MIT               | Milkdown editor core                 |
| `@milkdown/ctx`                 | `7.21.3`                 | MIT               | Milkdown context management          |
| `@milkdown/prose`               | `7.21.3`                 | MIT               | ProseMirror integration for Milkdown |
| `@milkdown/preset-commonmark`   | `7.21.3`                 | MIT               | CommonMark preset for Milkdown       |
| `@milkdown/preset-gfm`          | `7.21.3`                 | MIT               | GFM preset for Milkdown              |
| `@milkdown/plugin-listener`     | `7.21.3`                 | MIT               | Milkdown markdown export listener    |
| `@milkdown/plugin-history`      | `7.21.3`                 | MIT               | Milkdown undo/redo history plugin    |
| `@milkdown/plugin-clipboard`    | `7.21.3`                 | MIT               | Milkdown clipboard plugin            |
| `@milkdown/utils`               | `7.21.3`                 | MIT               | Milkdown command and export helpers  |
| `@milkdown/crepe`               | `7.21.3`                 | MIT               | Milkdown playground-like editor UI   |
| `happy-dom`                     | `20.11.1`                | MIT               | Test-only DOM runtime for Milkdown   |
| `graphology`                    | `0.26.0`                 | MIT               | Knowledge graph data model           |
| `graphology-layout-forceatlas2` | `0.10.1`                 | MIT               | Graph layout                         |
| `sigma`                         | `3.0.3`                  | MIT               | Graph visualization                  |
| `lucide-react`                  | `0.468.0`                | ISC               | UI icons                             |
| `@tauri-apps/cli`               | `2.11.3`                 | Apache-2.0 OR MIT | Tauri development/build CLI          |
| `esbuild`                       | `0.25.12`                | MIT               | Desktop asset bundling               |

### Rust

| Crate                 | Current resolved version | License                   | Usage                          |
| --------------------- | ------------------------ | ------------------------- | ------------------------------ |
| `tauri`               | `2.11.3`                 | Apache-2.0 OR MIT         | macOS desktop shell runtime    |
| `tauri-build`         | `2.6.3`                  | Apache-2.0 OR MIT         | Tauri build integration        |
| `tauri-plugin-dialog` | `2.7.1`                  | Apache-2.0 OR MIT         | Native file/dialog integration |
| `tauri-plugin-global-shortcut` | `2.3.2`           | Apache-2.0 OR MIT         | macOS quick-capture shortcut boundary |
| `serde`               | `1.0.228`                | MIT OR Apache-2.0         | Serialization                  |
| `serde_json`          | `1.0.150`                | MIT OR Apache-2.0         | JSON serialization             |
| `bytes`               | `1.12.0`                 | MIT                       | Bounded HTTP body values       |
| `http-body-util`      | `0.1.3`                  | MIT                       | HTTP body adapter utilities    |
| `hyper`               | `1.10.1`                 | MIT                       | Personal-local HTTP/1 server   |
| `hyper-util`          | `0.1.20`                 | MIT                       | Tokio-to-Hyper server adapter  |
| `tokio`               | `1.52.3`                 | MIT                       | Local listener runtime         |
| `uuid`                | `1.23.3`                 | Apache-2.0 OR MIT         | ID generation in adapters      |
| `sha2`                | `0.10.9`                 | MIT OR Apache-2.0         | Content hashing                |
| `base64`              | `0.22.1`                 | MIT OR Apache-2.0         | Binary/text encoding           |
| `image`               | `0.25.10`                | MIT OR Apache-2.0         | PNG/image handling             |
| `rusqlite`            | `0.40.2`                 | MIT                       | Selected embedded FTS5 adapter |
| `tantivy`             | `0.26.1`                 | MIT                       | Deferred benchmark candidate; not a runtime dependency |
| `pulldown-cmark`      | `0.13.4`                 | MIT                       | Markdown parsing in adapters   |
| `similar`             | `3.1.1`                  | Apache-2.0                | Document diff                  |
| `objc2-app-kit`       | `0.3.2`                  | Zlib OR Apache-2.0 OR MIT | macOS AppKit integration       |
