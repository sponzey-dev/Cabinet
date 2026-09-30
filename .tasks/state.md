# 개발 루프 상태
Status: Active
목표: macOS 로컬 앱에서 공유 첨부·문서 복원·백업/복구 후 데이터 보존을 보장한다.
현재 작업: task003
현재 상태: task002 완료. task003의 package-only CLI가 보존 흐름을 첫 synthetic process에서 만들고, 재실행 process가 current/history·association·bytes·Canvas·Graph를 검증하도록 추가했다. TypeScript 1,031/1,031과 release/serial 성능 gates 모두 통과했다.
다음 작업: fresh unsigned macOS package build → same-receipt packaged UI/REST/data-preservation initial/restart probe, 이후 PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE status 동기화.
마지막 검증: `build_desktop_assets.mjs` PASS; TS 1,031/1,031; package-probe TS 14/14; binary process-restart test 1/1; documented Rust/Tauri/p95 gates PASS.
문서 동기화: `src-tauri/source.md`, `src-tauri/src/source.md`, `scripts/source.md`, `apps/desktop/tests/source.md` 반영. 제품 문서는 새 receipt 이후 업데이트 예정.
차단 요인: 없음
