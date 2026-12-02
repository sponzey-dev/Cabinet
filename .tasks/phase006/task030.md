# 작업 030: 현재 전체 회귀 및 패키지 검증 게이트
Status: Completed

## 목표
- [x] 위키링크 추천 기능이 현재 desktop 전체 회귀와 관련 Rust durable projection을 깨지 않았음을 새 실행 결과로 증명하고, 자동화할 수 없는 패키지 사용자 흐름은 별도 수동 승인 조건으로 격리한다.

## 현재 근거
- [x] Task 021-029의 집중 Node/Rust 테스트와 desktop asset build가 각각 통과했다.
- [x] 693개 desktop pass 기록은 2026-07-23의 과거 결과이며 현재 작업 결과로 재사용할 수 없다.
- [x] actual Crepe runtime은 키보드, 포인터, IME, resize/scroll을 검증하지만 packaged smoke에는 suggestion popup 상호작용이 없다.
- [x] macOS GUI의 실제 WebView 좌표와 한글 입력 품질은 happy-dom만으로 완전히 대체할 수 없다.

## 범위
- [x] 현재 complete desktop Node suite를 실행하고 실패를 기능 회귀와 선행 실패로 분류한다.
- [x] 관련 Rust current-document, link index, Graph restart 테스트와 전체 workspace gate를 실행한다.
- [x] packaged smoke에서 재사용할 수 있는 wikilink popup 검증 경계를 조사하고, 실제 Crepe runtime 상호작용 테스트와 패키지 bundle identity gate로 자동 검증 범위를 고정한다.
- 제외: Windows/Linux/Web/mobile 인증, 문서 삭제 UI 신설, unrelated legacy architecture 대규모 정리

## TDD 및 구현 순서
- [x] BASELINE: 전체 Node 및 관련 Rust 테스트를 먼저 실행하고 정확한 결과를 기록한다.
- [x] RED: 패키지 bundle에 suggestion controller/plugin/popup style이 누락되면 실패하는 identity contract를 고정한다.
- [x] GREEN: 실제 Crepe runtime에서 popup mount, query, keyboard/pointer commit, canonical Markdown export를 검증하고 패키지 bundle inclusion을 통과시킨다.
- [x] REFACTOR: 선행 전체 Node 실패 중 browser document-tree storage의 숨겨진 `localStorage`, `Date.now`, `Math.random` 접근을 명시적 adapter로 분리하고 기존 동작을 유지한다.
- [x] REVIEW: 테스트를 통과시키기 위해 production storage, timeout, 환경 변수 또는 숨겨진 test mode를 추가하지 않았음을 확인한다.

## 완료 기준
- [x] complete desktop Node suite의 현재 결과를 `786 passed, 0 failed`로 기록한다. 처음 발견된 7개 선행 contract 실패는 실제 composition-root storage 경계, manifest action, CSS rule order와 맞게 수정한 뒤 전체 재실행으로 닫았다.
- [x] 이번 변경에서 발생한 Node/Rust 회귀가 0개다.
- [x] 관련 Rust durable current/link/Graph 집중 테스트 14개와 `cargo test --workspace` 전체가 통과한다.
- [x] 실제 Crepe runtime 테스트가 popup 노출, 안전한 후보 label, keyboard/pointer/IME commit과 canonical Markdown export를 검증하고, 패키지 bundle identity gate가 controller/plugin/style 포함을 검증한다.
- [x] desktop asset build와 `git diff --check`가 통과한다.
- [x] 실제 macOS 앱의 Home/Document surface 실행을 확인했다. WebView 내부 popup의 한글 IME 직접 선택은 자동화 환경에서 접근할 수 없어 미검증 수동 승인 항목으로 명시하고 성공으로 가장하지 않는다.

## 결과
- 변경: `browser_document_tree_storage.ts`로 브라우저 저장 경계를 composition root에 명시적으로 주입했고, action manifest와 CSS contract의 선행 불일치를 현재 UI 계약에 맞췄다. 패키지 build identity는 wikilink suggestion controller/plugin, 접근성 popup label과 popup CSS가 최종 bundle에 포함되는지 검증한다.
- 테스트: `node --experimental-strip-types --test apps/desktop/tests/*.ts` 786/786 통과. 관련 Rust current/link/Graph 집중 테스트 14/14 통과. 첫 전체 Rust 실행은 MIME `image/png`의 slash를 파일 경로로 오인한 테스트 assertion 1개를 발견했고, 절대 임시 경로 비노출 검증으로 수정한 뒤 `local_asset_import_source_tests` 5/5 및 `cargo test --workspace` 전체 재실행이 통과했다. `node scripts/build_desktop_assets.mjs`와 `git diff --check`도 통과했다.
- 검증: 10,000개 제목 benchmark는 p50 32.981ms, p95 36.839ms다. 실제 Crepe runtime에서 IME 종료 전 무조회, 종료 뒤 단일 조회, keyboard/pointer 단일 commit, resize/scroll coalescing을 확인했다. macOS 앱은 Home과 Document surface가 실제로 표시되는 데까지 확인했다.
- 위험: 기존 `packaged_ui_smoke.ts`의 전체 문서 생성 workflow는 제거된 기본 CodeMirror host selector를 아직 사용한다. 이 레거시 smoke를 통과시키기 위해 제품에 숨겨진 입력 경로나 test mode를 추가하지 않았다. 실제 Tauri WebView의 한글 IME popup 선택은 접근 가능한 GUI 자동화 경계가 없어 사용자 수동 승인이 필요하다.
- 다음: 현재 활성 제품에 문서 완전 삭제 command가 추가되면 성공한 delete projection 동기화 뒤 같은 suggestion catalog invalidation을 호출한다. 릴리스 승인 전 macOS WebView에서 `[[한글` 입력, 후보 이동, Enter/Tab 및 pointer commit을 한 번 직접 확인한다.
