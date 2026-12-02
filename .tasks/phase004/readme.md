# Sponzey Cabinet Task Workspace

최종 갱신일: 2026-07-21

## 현재 상태

- 현재 활성 `.tasks/plan.md`는 없다.
- 현재 `.tasks`는 Git 추적 대상이 아니며 로컬 작업 계획과 phase archive 보관 영역이다.
- 확인된 archive 디렉터리는 `.tasks/phase001`, `.tasks/phase002`, `.tasks/phase003`, `.tasks/phase_mvp`다.
- archive 안의 task checkbox와 과거 plan은 현재 source fingerprint의 완료 증거가 아니다.
- 새 개발 목표가 생기면 `.tasks/plan.md`를 먼저 만들고, 그 plan을 기준으로 새 task를 생성해야 한다.

## 현재 제품 기준

- 현재 제품 기준선은 macOS 개인용 로컬 데스크톱 앱이다.
- Windows/Linux, Web/iOS/Android, self-host, SaaS, 멀티 사용자, 실시간 협업은 사용자의 명시적 요구 전까지 개발 범위가 아니다.
- 문서 제목은 Markdown 본문의 첫 번째 물리적 줄에서 파생한다.
- 일반 UI에는 내부 document ID, version ID, asset ID, snapshot path, Git 용어, 문서 파일명을 문서 제목 대신 노출하지 않는다.
- Home, Document, Graph, Canvas, Assets, Backup route는 공통 workspace shell을 공유한다.
- 좌측 하단 문서 바로가기는 route별 임시 데이터가 아니라 root-owned recent document shortcuts를 사용한다.
- Document 메뉴는 마지막 작업 문서를 우선 재개하고, 명시적 검색 action 없이 검색 화면으로 이동하지 않는다.

## 실행과 검증

개발 앱 실행:

```sh
scripts/run_desktop_app.sh
```

표준 Rust 검증:

```sh
cargo test --workspace
```

표준 desktop JS 검증:

```sh
node --experimental-strip-types --test apps/desktop/tests/*.ts
```

## 새 Plan 작성 기준

새 `.tasks/plan.md`를 작성할 때는 `PROJECT.md`, `AGENTS.md`, `ROADMAP.md`, `MVP_RELEASE.md`, `TECHNICAL_DECISIONS.md`를 먼저 읽는다.

새 plan은 다음을 명시해야 한다.

- 이번 목표가 개인용 macOS 로컬 데스크톱 범위인지 확인한다.
- 변경할 사용자 흐름과 route를 명확히 적는다.
- 도메인, 유스케이스, adapter, UI 책임을 분리한다.
- 실패 테스트, 최소 구현, 리팩터링 순서를 포함한다.
- 설정은 bootstrap 1회 수신과 명시적 전달 원칙을 따른다.
- Product Log, Field Debug Log, Development Log 분리를 유지한다.
- 상태가 3개 이상이거나 실패/재시도가 있으면 상태머신으로 정의한다.
- 검색/조회는 p95 300ms 목표와 측정 방법을 포함한다.
- 내부 ID와 파일 경로가 사용자 UI에 노출되지 않는지 검증한다.