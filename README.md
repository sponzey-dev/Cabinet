# Sponzey Cabinet

프로젝트 정의 정리일: 2026-11-02

사용자 확인 방향: 개인용 로컬 우선, 장기 확장 분리 유지

## 1. 프로젝트 소개

Sponzey Cabinet은 **개인이 자신의 PC에서 문서·첨부 자료·메모를 작성하고, 검색과 관계 탐색으로 다시 활용하며, 변경 이력과 백업으로 관리하는 로컬 우선 지식 관리 앱**이다.

여러 문서와 파일을 보관하는 데서 끝내지 않고, 기록한 내용을 찾고 서로 연결해 다시 사용할 수 있게 하는 것이 목적이다. 개인 문서·위키·업무 기록·참고 자료를 지속적으로 축적하고 관리하는 개인 사용자를 대상으로 한다. 특정 직군 전용 도구나 회사의 조직 관리 시스템으로 현재 제품을 정의하지 않는다.

제품의 중심은 문서다. Markdown 원문이 저장의 기준이고, 첨부는 문서와 연결되는 별도 자산이며, Graph는 관계를 탐색하는 방식, Canvas는 문서·메모·자료를 공간적으로 정리하는 방식이다. 검색·빠른 메모·이력·백업은 이 자료를 계속 쌓고 다시 활용하도록 돕는다.

핵심 가치는 다음 세 가지다.

- 데이터 소유권: 기본 문서 작업과 자료 관리를 외부 계정·클라우드·별도 서버의 필수 사용에 묶지 않는다.
- 연결과 재사용: 문서, 링크, 첨부를 따로 쌓아두는 대신 검색·백링크·Graph·Canvas로 다시 찾고 맥락을 연결한다.
- 변경에 대한 신뢰: 현재 문서와 과거 이력을 구분하고, 비교·비파괴 복원·참조를 고려한 삭제·백업/복구를 제품 기능으로 다룬다.

기존 도구의 모든 기능을 한 번에 대체하는 범용 플랫폼이 아니라, 먼저 개인이 안정적으로 소유하고 사용하는 로컬 지식 관리 경험을 완성한다.

## 2. 프로젝트 목표

### 현재 제품이 달성하려는 결과

1. 생각과 자료를 바로 기록하고 정리할 수 있다. 빠른 메모를 Inbox에 모으고, 같은 문서를 열어 편집·연결·재사용한다.
2. 필요한 현재 지식에 빠르게 도달할 수 있다. 검색, 문서 링크·백링크와 Graph를 함께 사용하며 삭제된 문서나 오래된 projection을 현재 지식으로 오인하지 않는다.
3. 문서와 첨부의 변화를 이해하고 안전하게 되돌릴 수 있다. 버전 비교와 복원 미리보기를 제공하고, 다른 문서·Canvas가 참조하는 원본은 삭제하지 않는다.
4. 개인 PC에서 운영할 수 있다. 일반 사용에 외부 DB·검색 서버·Git CLI·Node.js·수동 환경 파일 편집을 요구하지 않는 설치형 제품을 목표로 한다.
5. 원본 모델을 유지하면서 표현과 접근 방식을 확장한다. 편집기·Graph·Canvas·선택적 API가 서로 다른 문서 저장 모델을 만들지 않는다.

이 목표의 판단 기준은 화면이나 버튼의 존재가 아니라 실제 저장 결과·재시작 후 읽기·오류/복구 동작이다. 정상 인덱스와 명시된 데이터 조건에서 사용자 검색·조회 p95 300ms, local 10k UI 검색 p95 150ms 및 검색 반영 p95 1초는 기존 개발 목표를 유지한다. 모든 규모·환경에서의 무조건적인 응답 시간 보장이 아니며, 조건은 [품질 목표](.docs/architecture/quality-targets.md), 실제 결과는 [검증 기록](.docs/release/evidence.md)이 소유한다.

### 현재 범위와 장기 방향

| 구분 | 정의 | 현재 상태와 경계 |
| --- | --- | --- |
| 현재 제품 | 개인용 로컬 지식 관리 앱 | macOS 단일 사용자 데스크톱이 구현·검증 기준이다 |
| 개인용 후속 확장 | AI 기반 지식 검색·인용·추천, 외부 연동, plugin, 더 넓은 import/export | 기존 목표에 있는 후속 방향이며 현재 제공 기능 또는 착수 승인으로 취급하지 않는다 |
| 플랫폼 확장 | Windows·Linux·Web·iOS·Android | 장기 대상이다. 공통 core/adapter 경계를 유지하되 현재 지원·인증을 주장하지 않는다 |
| 공유 제품 확장 | 회사 공유 지식, 권한을 고려한 검색·외부 접근 | 별도 승인 이후의 방향이다. 현재 개인용 앱의 기본 UI·작업·릴리스 gate에 넣지 않는다 |

MCP·원격/shared 접근·신규 write API·self-host·SaaS·멀티 사용자·실시간 협업·조직/RBAC UI·SSO/SCIM·과금·관리자 콘솔은 현재 개발·릴리스 범위가 아니다. 장기 확장 가능성을 남기는 것과 그 기능을 지금 구현하는 것은 구분한다.

### 개발 완료와 제품 출시의 구분

2026-10-13 기록상 최근 완료된 계획은 **개인 로컬 첨부 수명주기 A1~A4**다. 저장 보호, 원본 삭제·복구, 기존 Assets 연결과 같은 Mac에서의 자동 기능·성능·재시작 인수를 포함한다. 이 완료를 전체 장기 제품 목표나 공개 출시 완료로 확대하지 않는다.

현재 남아 있는 별도 인증은 clean-machine 설치, 사람의 GUI·실사용 입력 확인, production Keychain, 서명/notarization·공개 배포·최종 RC 승인 등이다. 맥 시스템 장애 원인 해결이나 host 안정성도 이 자동 인수의 결론이 아니다. [완료 계획](.tasks/phase030/plan.md)과 [artifact별 증거](.docs/release/evidence.md)를 구분해 읽는다. 이번 프로젝트 정의 정리에서는 앱·기능·설치를 새로 실행하거나 인증하지 않았다.

다음 우선순위는 **기존 macOS 앱의 같은 Mac 실사용 준비**로 사용자 확인을 받았다. 입력·재시작·오류 복구·사용자 안내를 기존 기능의 한 여정으로 검증한다. 내부 file-backed 저장소는 유지한다. [프로젝트 계획](.docs/plans/plan.md)과 [실사용 인수 사례](.docs/plans/macos-personal-readiness.md)는 작성됐으며 실행 전이다. 다른 컴퓨터·서명·공개 배포는 이번 범위에 포함하지 않는다.

## 3. 프로젝트 기능

### 핵심 사용 흐름

빠르게 기록 → 문서로 정리하고 자료 첨부 → 링크·Graph·Canvas로 연결 → 검색으로 재발견 → 이력 비교·복원·백업으로 관리하는 흐름을 기본으로 한다.

아래는 현재 코드와 기록에서 확인되는 기능 경계다. 각 기능의 모든 조합이나 전체 출시 승인을 뜻하지 않는다.

| 기능 | 사용자 행동과 결과 | 상태 |
| --- | --- | --- |
| 문서·위키 작성 | Markdown 기반 문서를 읽고 편집·저장한다. 첫 번째 물리적 줄에서 제목을 파생한다 | 구현·자동 검증 기록 있음 |
| 빠른 메모·Inbox | 빠른 입력을 canonical 문서로 저장하고 Inbox에서 이어 정리한다 | 구현·자동 검증 기록 있음. 실제 사용자 단축키·IME 인증은 별도 |
| 검색·문서 연결 | 현재 문서를 검색하고 Wikilink/Markdown link, 백링크와 태그로 관련 기록에 도달한다 | 구현·검증된 기능 경계 있음 |
| Graph | 전역/문서 중심 관계와 고아 문서를 탐색한다. Home에서는 같은 지식 지도의 요약을 본다 | 구현·검증된 기능 경계 있음 |
| Canvas | 문서·메모·첨부를 자유 배치하고 연결해 자료의 맥락을 정리한다 | 구현·검증된 기능 경계 있음 |
| 문서 이력·비교·복원 | 현재 대 과거, 과거 대 과거를 비교하고 미리보기 후 과거 내용으로 새 버전을 만든다 | 구현·자동 검증 기록 있음 |
| 첨부·Assets | 파일을 등록·미리보기·열기·연결/해제하고, 참조가 없는 원본만 확인 후 삭제한다 | 최근 첨부 수명주기 계획에서 실제 앱·저장·재시작 인수 |
| 로컬 백업·복구 | 문서 current/history·첨부·Canvas를 포함하는 workspace를 백업하고 복구한다 | 구현·검증된 기능 경계 있음 |
| 선택적 로컬 REST 조회 | 명시적으로 허용한 같은 PC의 client가 기존 current read/search 기능을 사용한다 | opt-in loopback read/search 구현. 원격 서버·MCP·write API가 아님 |

### 문서·탐색 경험의 기준

- 기본 편집기는 Crepe-backed Milkdown WYSIWYG/Live Preview다. CodeMirror는 명시적으로 여는 `원문 편집` modal에서만 사용하며, 적용 전 초안과 취소/Escape를 구분한다.
- 저장 기준은 항상 Markdown source다. 지원하지 않는 블록이나 링크/첨부 문법은 원문 손실 없이 안전한 표시와 `원문에서 편집` 경로를 제공한다. 편집기 내부 상태를 별도 문서 원본으로 저장하지 않는다.
- Home·Document·Graph·Canvas·Assets·Backup은 같은 workspace shell과 최근 문서 바로가기를 공유한다. 메뉴 이동만으로 바로가기 목록이 임시 검색 결과나 선택 항목으로 바뀌지 않으며, Document 메뉴는 마지막 작업 문서를 우선 재개한다.
- 문서 링크 추천은 현재 workspace의 첫 줄 파생 제목을 사용한다. Graph는 current 문서와 관계를 기준으로 전역/로컬 보기, 태그·안전 검색식·그룹·시간순 탐색과 표시/물리 설정을 제공한다. 세부 상한과 동작은 [문서 계약](.docs/domains/documents/contract.md), [탐색 계약](.docs/domains/exploration/contract.md)과 [기술 결정](.docs/decisions/technical-decisions.md)을 따른다.
- Canvas는 문서·첨부·자유 배치 메모를 연결하고 관계 강조·선택·명시적 열기·context menu를 제공한다. Canvas 메모를 Inbox의 별도 문서 저장 모델로 사용하지 않는다.

### 데이터 관리의 기준

첨부 등록, 문서와의 연결, 연결 해제, 원본 삭제는 서로 다른 기능이다. 한 문서에서 연결을 해제해도 다른 current 문서나 보관된 current Canvas가 참조하는 원본은 보존한다. 원본 삭제는 current 참조가 모두 0일 때만 허용하며 history와 기존 backup/export를 함께 삭제하지 않는다. 이미 원본이 삭제된 과거 문서의 복원은 성공으로 가장하지 않고 차단하고, 이후 생성하는 백업에는 삭제한 원본 bytes를 포함하지 않는다.

문서 복원은 과거 snapshot을 덮어쓰지 않고 새 버전을 만든다. 미리보기 이후 current가 바뀌면 충돌로 처리하며, 저장·삭제·복원의 부분 실패를 성공으로 표시하지 않는다. 재시도 가능한 중단은 같은 요청으로 재개한다. 현재 문서 완전 삭제 역시 version history·공유 첨부 원본 삭제와 다르다. 내부 ID·저장 경로·Git 용어 대신 사용자가 이해하는 제목·시각·상태로 안내한다.

구현과 검증의 상세 상태는 [요구사항 상태표](.docs/product/capabilities.md), 보존·삭제·복원 규칙은 [데이터 정책](.docs/policies/data-lifecycle.md), 실패/재시작·artifact 증거는 [검증 기록](.docs/release/evidence.md)이 소유한다. AI 답변 생성, 다중 기기 동기화, 공유 협업과 광범위 connector는 위 현재 기능 목록에 포함하지 않는다.

## 4. 프로젝트 서비스 형태

현재 서비스 형태는 개인 PC에 설치하는 단일 사용자 macOS 데스크톱 앱이다. 제품 이용을 위한 자체 서버 운영이나 SaaS 가입을 기본 전제로 하지 않는다. 기본 로컬 문서 작업과 선택적 외부 접근을 분리한다.

- 배포 형태: Tauri 기반 `.app`와 `.dmg`. 현재 기록된 artifact는 Apple Silicon arm64 unsigned 빌드이며, 설정상 최소 macOS 버전은 26.0이다. 실제 호환성·설치 승인 범위는 해당 artifact의 증거로 판단한다.
- 실행·데이터: 로컬 문서/버전 저장소, 첨부 원본 저장소와 내장 검색 인덱스를 앱이 관리한다. Markdown을 저장 기준으로 삼는다는 것이 임의 폴더의 외부 동시 편집이나 모든 export 형식을 이미 지원한다는 뜻은 아니다.
- API: 선택적으로 켜는 personal-local REST read/search는 desktop-owned loopback 기능이다. 일반 서버 배포나 원격 공유 제품과 동일시하지 않는다.
- Web 코드: 데스크톱 UI 및 개발용 preview의 기반이다. 운영 Web 서비스 제공이나 별도 웹 제품 인증을 뜻하지 않는다.
- 향후 클라이언트: Windows/Linux native와 Web/iOS/Android는 공통 domain/usecase/port를 재사용할 수 있는 장기 대상이며 현재 릴리스 지원 목록이 아니다.

유료 상품 구성·가격·구독·지원 정책은 이 정의에서 새로 결정하지 않는다. 별도 서면 상용 라이선스 정책과 제품 판매/운영 모델은 구분한다.

## 5. 프로젝트 기술 스택

아래는 현재 manifest·lockfile·구현에서 확인한 사용 기술이다. 이번 정의 작업으로 새 기술을 선정하거나 의존성을 추가하지 않았다.

| 역할 | 현재 사용 기술 | 경계 |
| --- | --- | --- |
| 도메인·유스케이스·포트 | Rust 2024 workspace | 비즈니스 규칙과 외부 I/O를 분리하는 Layered/Clean Architecture |
| 데스크톱 실행·플랫폼 연동 | Tauri 2, macOS adapter | 파일 선택·창·단축키 등 플랫폼 차이를 외부 경계에서 처리 |
| UI | TypeScript, React, Lucide | workspace shell과 문서·탐색 화면의 presentation |
| 문서 편집 | Milkdown/Crepe, CodeMirror 6 | 기본 WYSIWYG/Live Preview와 원문 modal. Markdown source는 동일 |
| 현재 문서·이력·첨부 저장 | 로컬 파일 기반 저장소, `LocalVersionStore`, content-addressed asset store | current/history와 문서-asset 연결을 분리. 사용자 Git CLI 불필요 |
| 검색 | bundled SQLite / FTS5 | canonical 원본과 별도인 검색 projection. 외부 검색 서버 불필요 |
| Graph·배치·렌더링 | Graphology, ForceAtlas2, Sigma 및 공통 topology adapter | 데이터/배치/표현을 구분하고 Graph·Canvas 간 계약을 공유 |
| 로컬 HTTP | Hyper, Tokio 및 관련 HTTP crate | 선택적 personal-local REST read/search 경계 |
| 개발·검증·패키징 | Node.js, esbuild, Tauri CLI, Rust/Cargo, happy-dom 및 브라우저 기반 검증 | 개발 도구이며 설치 앱의 사용자 runtime 요구사항이 아님 |

기술 선택 상태를 다음처럼 구분한다.

- 채택·사용: 내장 FTS5 검색과 file-backed 버전 저장소.
- 비교 후보/과거 자료: Tantivy는 검색 엔진 비교 후보이며 현재 제품 검색 엔진으로 소개하지 않는다.
- 현재 단계 확정(DOC-09): file-backed `LocalVersionStore`를 유지하고 Git 전환은 별도 후속 결정으로 둔다. 이번 실사용 준비에 데이터 형식 변경이나 Git migration을 포함하지 않는다. [사용자 결정](.docs/decisions/product-direction.md)을 따른다.
- 장기 방향: AI/provider, connector, plugin 및 타 플랫폼 adapter의 세부 선택·우선순위는 후속 논의 대상이다.

## 6. 프로젝트 설치 및 실행 방법

### GitHub Release

[`macOS release` 워크플로](.github/workflows/macos-release.yml)가 `v1.2.3` 형식의 태그가 푸시되면 태그에서 앱 버전을 가져와 Apple Silicon용 DMG를 빌드한다. 디스크 이미지 안의 앱이 빌드 결과와 일치하고 데이터 보존·재시작·로컬 REST 검사를 통과하면 해당 태그의 GitHub Release에 DMG와 SHA-256 체크섬을 올린다. 대상은 macOS 26.0 이상이며 DMG는 서명과 공증을 거치지 않는다.

기존 태그의 배포를 복구하려면 GitHub Actions에서 `macOS release` → `Run workflow`를 열고 `main`을 선택한다. `version_tag`에 기존 태그를 입력하고 `publish_release`를 켜면 해당 태그의 소스를 새로 빌드한다. 워크플로는 태그의 커밋을 대조하고 초안에 올린 DMG와 체크섬을 다시 내려받아 빌드 결과와 일치할 때 공개한다.

빌드만 확인할 때는 `publish_release`를 기본값으로 두면 된다. 선택한 브랜치 또는 태그에서 빌드한 파일은 실행 결과의 `macos-arm64-release` 아티팩트로 받는다. 로컬에서도 같은 빌드 진입점을 쓸 수 있다.

```sh
node scripts/build_unsigned_macos_release.mjs --release-tag v0.0.0
```

GitHub Release에는 해당 태그의 소스 압축 파일도 표시된다. 공유 전에는 태그에 포함된 검증 로그와 개인 환경 경로를 확인한다. 과거 빌드와 설치 검증의 범위는 [검증 기록](.docs/release/evidence.md)을 따른다.

### Run

macOS Tauri 개발 앱을 실행한다.

```sh
scripts/run_desktop_app.sh
```

일반 개발 실행 진입점은 데스크톱 앱이다. 아래 build/검증 도구는 개발자 경계이며 설치 앱의 runtime 요구사항이 아니다.

현재 실행·빌드 도구의 역할:

- `scripts/run_desktop_app.sh`: macOS Tauri 개발 앱 실행
- `scripts/build_desktop_assets.mjs`, `scripts/desktop_asset_builder.mjs`: 데스크톱 앱 실행 전 React/desktop asset 생성
- `scripts/run_web_app.mjs`: 개발용 web preview. 제품 릴리스 범위가 아니다.
- `scripts/build_unsigned_macos_release.mjs`: project-local Tauri의 fresh arm64 app/DMG 빌드와 read-only DMG identity 확인. `--release-tag vX.Y.Z`는 번들 버전을 지정하고 `--receipt-file <새 JSON 경로>`는 검증된 digest receipt를 기록한다.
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

기존 검증 수치·source/app 지문과 Task020 등 과거 receipt는 각 당시 artifact의 기록이다. 저장소에 마지막으로 기록된 2026-10-13 첨부 수명주기 완료와 최종 receipt, 별도 미실행 인증은 [MVP_RELEASE](.docs/release/evidence.md)와 [완료 계획](.tasks/phase030/plan.md)에서 확인한다. 이 README의 정의 갱신은 해당 검증을 2026-11-02에 재실행했다는 뜻이 아니다.

## 7. 라이선스

프로젝트의 오픈소스 배포 라이선스는 [GNU General Public License v3.0 only](LICENSE)이며 Cargo workspace metadata는 `GPL-3.0-only`다.

[COMMERCIAL-LICENSE.md](COMMERCIAL-LICENSE.md)는 GPL과 다른 조건이 필요한 사용·재배포·통합에 대한 별도 서면 상용 라이선스 정책을 설명한다. 이 README는 새 사용 허가나 가격·지원·보증 조건을 부여하지 않으며, 실제 조건은 해당 라이선스 및 서면 계약을 따른다. 이번 정의 작업으로 라이선스 파일이나 정책을 변경하지 않았다.

### 주요 외부 라이브러리와 라이선스

아래는 기존 README의 주요 라이브러리 목록을 보존한 것이다. 프로젝트 코드와 외부 의존성의 라이선스는 구분하며, 배포 시 포함되는 third-party 고지는 별도 검토 대상이다. 버전은 저장소 manifest/lockfile 기준이지 최신 upstream 버전의 권장이 아니다.

#### JavaScript / TypeScript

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

#### Rust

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

## 참고 문서와 소스 탐색

- [문서 지도](.docs/README.md): 제품·정책·설계·계획의 기준 위치와 이관표
- [제품 개요](.docs/product/overview.md), [REQ 기능 지도](.docs/product/capabilities.md): 목표·기능별 명세/구현/검증 상태
- [AGENTS.md](AGENTS.md): 아키텍처, TDD, 설정, 로그와 상태머신 규칙
- [프로젝트 계획](.docs/plans/plan.md): 기존 macOS 앱 실사용 준비의 단계·완료 조건
- [개발 실행 계획](.tasks/plan.md): 단계별 검증·완료 기준·첫 실행 작업
- [실사용 인수 명세](.docs/plans/macos-personal-readiness.md): 실제 입력·저장·오류·재시작의 검증 사례
- [검증 기록](.docs/release/evidence.md): 과거 macOS 자동 인수 증거와 미실행 범위
- [기술 결정](.docs/decisions/technical-decisions.md), [제품 방향 결정](.docs/decisions/product-direction.md): 현재 선택·DOC-09와 사용자 답변
- [RESEARCH.md](RESEARCH.md): 참고 제품과 OSS 조사 기록
- [MD-RESEARCH.md](MD-RESEARCH.md): Markdown 편집기 후보 조사와 당시 구현 기록
- [NATIVE-DEPENDENCY-GATE.md](NATIVE-DEPENDENCY-GATE.md): P2 quick-capture native dependency, license and least-privilege gate
- [LICENSE](LICENSE), [COMMERCIAL-LICENSE.md](COMMERCIAL-LICENSE.md): 배포 라이선스와 별도 서면 허가 경계

소스 탐색은 [desktop UI](apps/desktop/src/source.md), [desktop tests](apps/desktop/tests/source.md), [Tauri package](apps/desktop/src-tauri/source.md), [Tauri runtime](apps/desktop/src-tauri/src/source.md), [build scripts](scripts/source.md), [OpenAPI](contracts/openapi/source.md)에서 시작한다. Rust 계층은 [domain](crates/cabinet-domain/src/source.md), [ports](crates/cabinet-ports/src/source.md), [usecases](crates/cabinet-usecases/src/source.md), [core](crates/cabinet-core/src/source.md), [adapters](crates/cabinet-adapters/src/source.md), [platform](crates/cabinet-platform/src/source.md), [server](crates/cabinet-server/src/source.md) 인덱스를 사용한다. 인덱스는 코드·테스트 검증을 대체하지 않는다.
