# 작업 006: Desktop CSP and capability baseline
Status: Completed

## 목표와 범위
- [x] desktop Tauri config가 null CSP 대신 local asset, Tauri IPC, inline editor style와 image/blob preview에 한정된 CSP를 선언한다.
- [x] default capability가 main window의 core baseline만 가지며 plugin filesystem/shell/dialog permissions를 추가하지 않음을 contract로 고정한다.
- 제외: 새 command, network API, REST transport, UI behavior와 product domain 변경.

## 방법 선택
- 현재 순간: frontend uses Tauri invoke, `fetch(blob:)`, data/blob image preview이며 external network fetch와 plugin JS APIs는 발견되지 않았다; config CSP는 null이다.
- 대상 언어·실행 단위: Tauri JSON config/capability and Rust config contract test.
- 지배적 위험: CSP가 editor preview/IPC를 막거나 convenience를 위해 external origin·broad plugin permission을 다시 허용하는 것.
- 선택한 방법론·패턴: TDD; explicit allowlist string and negative config assertions.
- 검증 근거·종료 기준: config contract가 null/forbidden origin/plugin permission을 거부하고 full Tauri build가 schema를 수용한다.

## 검증
- [x] RED: null CSP가 config contract에서 실패했다.
- [x] GREEN: local asset/IPC/blob/data/inline-style allowlist와 focused tests가 통과한다.
- [x] REFACTOR: CSP source set을 single config string과 contract assertions로 고정했다.
- [x] DOCS: `apps/desktop/src-tauri/source.md` security config boundary를 동기화했다.
- [x] REVIEW: frontend invoke/blob/image preview 근거, external origin·plugin permission 부재와 fresh Tauri build를 확인했다.

## 결과
- 변경: bounded CSP and core-only capability contract
- 테스트: `cargo test -p cabinet-desktop-shell --test release_security_config_contract_tests` -> PASS (1); bundle config contract PASS (1); fresh Tauri build PASS
- 문서: `apps/desktop/src-tauri/source.md` 갱신
- 위험/다음: packaged UI smoke가 CSP runtime compatibility를 최종 확인해야 한다. app icon approval은 여전히 필요하다.
