# 개발 루프 상태
Status: Awaiting Manual Acceptance
목표: `[[` 입력 시 현재 workspace 문서를 안전하게 추천하고 기존 Markdown 저장·링크 흐름으로 연결한다.
현재 작업: task030
완료 작업: task021-task030 및 기존 Milkdown/Crepe 기본 surface
현재 상태: 구현과 자동 회귀 게이트는 완료했고 실제 macOS WebView의 한글 IME popup 선택 수동 승인만 남았다.
다음 작업: 사용자가 macOS 앱에서 `[[한글` 후보 popup의 keyboard/pointer commit을 직접 확인한다. 문서 완전 삭제 UI가 제품 범위에 추가될 때 delete mutation invalidation을 연결한다.
마지막 검증: desktop Node 786/786, 관련 Rust 14/14, `cargo test --workspace`, desktop asset build, diff check -> PASS. macOS Home/Document surface launch -> 확인.
제약:
- 기존 Crepe surface와 canonical Markdown 저장 계약을 유지한다.
- UI에 내부 ID·파일명·저장 경로를 노출하지 않는다.
- 후보 외부 I/O는 provider 경계에만 둔다.
차단 요인: 현재 자동화 도구는 Tauri WebView 내부 편집 surface를 노출하지 않아 실제 한글 IME popup 수동 동작을 대신 검증할 수 없다.
