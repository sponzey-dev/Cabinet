# Sponzey Cabinet

Sponzey Cabinet은 개인 사용자가 자신의 PC에 설치해 문서, 파일, 링크, Graph와 Canvas를 직접 소유하고 관리하는 로컬 우선 지식 관리 앱이다. 현재 제품 및 릴리스 검증 범위는 macOS 단일 사용자 데스크톱 앱이다. 멀티 사용자, 서버 호스팅, SaaS와 실시간 협업은 사용자의 명시적 요구 전까지 개발 범위에 포함하지 않는다.

## Current State

현재 구현 기준은 `personal_local_macos_desktop`이다. 데스크톱 UI는 Home, Document, Graph, Canvas, Assets, Backup route를 하나의 workspace shell 안에서 전환한다. 좌측 하단 문서 바로가기는 route별 검색 결과나 현재 화면에 따라 바뀌지 않고, root에서 계산한 최근 문서 목록을 모든 route가 공유한다. 사용자가 Home에서 문서를 열었다가 다른 메뉴로 이동한 뒤 Document 메뉴로 돌아오면 검색 화면으로 점프하지 않고 마지막 작업 문서를 우선 유지해야 한다.

현재 `.tasks/plan.md`는 Home Summary, Global Graph, Local Graph와 Canvas에 적용되는 공통 node viewer 계약, current document 전체를 기준으로 한 전역 Graph, 시간순 보기, 설정과 대규모 topology 검증 완료 상태를 기록한다. 현재 source와 macOS `.app`을 결합한 자동 회귀·패키지·재시작·1k/5k/10k 게이트와 실제 macOS GUI의 pointer, keyboard, drag, custom context menu, 설정, resize와 재시작 복원 승인이 모두 통과했다. 이전 phase archive는 완료 이력과 검증 근거로 참고하되, 새 릴리스 판정에서는 같은 source fingerprint에서 필요한 명령을 다시 실행해 확인한다.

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

현재 편집기는 기본 화면에서 Crepe-backed Milkdown runtime을 mount해 Milkdown playground와 가까운 WYSIWYG/Live Preview 흐름을 제공한다. Markdown heading marker, table alignment row, wikilink/source marker와 raw HTML은 일반 사용자에게 직접 노출하지 않으며, toolbar 명령은 Crepe adapter의 Milkdown command dispatch를 우선 실행하고 command 처리 결과는 Markdown source export를 통해 같은 canonical body로 반영한다. 링크/첨부 참조와 fallback block은 안전한 chip 또는 `원문에서 편집` 진입점으로 제공한다. `원문 편집` modal은 CodeMirror 기반 Markdown source editor이며, 수정 내용은 별도 적용 버튼 없이 같은 canonical body에 실시간 반영된다.

첨부 원본은 Markdown과 분리된 content-addressed asset store에 저장한다. 문서는 stable asset identity만 참조하며, 한 문서에서 연결을 해제해도 다른 문서나 Canvas의 참조가 남아 있으면 원본을 삭제하지 않는다.

복원은 기존 이력을 덮어쓰지 않는다. 사용자가 preview한 current version이 그대로일 때 대상 snapshot을 내용으로 하는 새 version을 만들고 current를 전환하므로, 복원 직전 상태도 계속 비교하거나 다시 복원할 수 있다. 내부 version ID, 파일 경로와 Git 용어는 일반 사용자 UI에 노출하지 않는다.

문서 완전 삭제는 저장 완료 문서에서 제목 기반 확인을 거친 current version을 guard로 사용한다. 삭제 성공 시 열린 문서를 빈 문서 화면으로 닫고 최근 문서, 좌측 문서 트리, Home, 검색, 링크와 Graph 삭제 작업을 동기화하지만, 과거 version history와 다른 곳에서 참조하는 asset 원본은 보존한다. 중간 fan-out 실패는 현재 문서를 유지한 `RecoveryRequired`로 남아 같은 요청으로 안전하게 재개된다.

## Run

macOS Tauri 개발 앱을 실행한다.

```sh
scripts/run_desktop_app.sh
```

개발 실행 진입점은 데스크톱 앱 하나만 제공한다. 과거 phase gate, smoke, server, mobile, web 실행 wrapper는 현재 개발 중 앱 구동용 스크립트가 아니므로 유지하지 않는다.

현재 남아 있는 스크립트는 다음 역할만 가진다.

- `scripts/run_desktop_app.sh`: macOS Tauri 개발 앱 실행
- `scripts/build_desktop_assets.mjs`, `scripts/desktop_asset_builder.mjs`: 데스크톱 앱 실행 전 React/desktop asset 생성
- `scripts/run_web_app.mjs`: 데스크톱 UI 개발 보조용 web preview entry. 제품 릴리스 범위는 아니다.

표준 검증 명령은 wrapper 없이 직접 실행한다.

```sh
node scripts/build_desktop_assets.mjs
node --experimental-strip-types --test apps/desktop/tests/*.ts
cargo test -p cabinet-usecases --test document_diff_tests --locked --offline
cargo test --workspace --locked --offline
```

2026-07-27 현재 `node scripts/build_desktop_assets.mjs`와 macOS Tauri release build가 통과했고, `node --experimental-strip-types --test apps/desktop/tests/*.ts`는 925/925 통과를 반환했다. `cabinet-desktop-shell`과 나머지 Rust workspace test는 서로 분리된 `CARGO_TARGET_DIR`에서 모두 통과했다. current source fingerprint는 `50773918e276b122876e988a26f8cca0325bc7869f3189df30997cb428d69150`, current app fingerprint는 `0e9e90ea00a45559a7a2bcb73203688ff6605bd66c612b38081ea098001b02f0`다.

같은 지문의 packaged UI smoke는 200 samples, p95 41ms, error 0, action 124, durable readback 58을 기록했다. 6개 route의 focus/keyboard와 203/203 named control, 첨부·Canvas 재시작 readback을 통과했다. packaged macOS WebView의 1k/5k/10k scale report는 profile 3, finding 0이며 lifecycle disposal 잔존 자원이 없다.

실제 release 앱에서 Home/Global/Local Graph의 hover, focus, node open, drag pin, custom-only context menu, zoom/pan, 설정, resize/route 왕복과 global/local preference 재시작 복원을 확인했다. 새 source fingerprint에서 릴리스 claim을 갱신할 때는 자동 packaged WebView 검증과 이 실제 앱 입력 matrix를 다시 수행한다.

## Project Documents

- [PROJECT.md](PROJECT.md): 최종 제품 목표와 기능 계약
- [AGENTS.md](AGENTS.md): 아키텍처, TDD, 설정, 로그와 상태머신 규칙
- [ROADMAP.md](ROADMAP.md): 단계별 범위, 산출물과 완료 조건
- [MVP_RELEASE.md](MVP_RELEASE.md): 현재 macOS 로컬 릴리스 범위와 검증 방법
- [RESEARCH.md](RESEARCH.md): 참고 제품과 OSS 조사 기록

## Third-Party Libraries and Licenses

아래 목록은 현재 repository manifest에 직접 선언된 주요 외부 라이브러리 기준이다. 내부 workspace 패키지와 crate는 Sponzey Cabinet 프로젝트 코드이며 workspace license는 현재 `UNLICENSED`다.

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
| `serde`               | `1.0.228`                | MIT OR Apache-2.0         | Serialization                  |
| `serde_json`          | `1.0.150`                | MIT OR Apache-2.0         | JSON serialization             |
| `uuid`                | `1.23.3`                 | Apache-2.0 OR MIT         | ID generation in adapters      |
| `sha2`                | `0.10.9`                 | MIT OR Apache-2.0         | Content hashing                |
| `base64`              | `0.22.1`                 | MIT OR Apache-2.0         | Binary/text encoding           |
| `image`               | `0.25.10`                | MIT OR Apache-2.0         | PNG/image handling             |
| `pulldown-cmark`      | `0.13.4`                 | MIT                       | Markdown parsing in adapters   |
| `similar`             | `3.1.1`                  | Apache-2.0                | Document diff                  |
| `objc2-app-kit`       | `0.3.2`                  | Zlib OR Apache-2.0 OR MIT | macOS AppKit integration       |
