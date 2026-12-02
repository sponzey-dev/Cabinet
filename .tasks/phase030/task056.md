# 작업 056: unsigned macOS 빌드의 직렬·오프라인 Cargo 전달 계약
Status: Completed

## 목표
- [x] Phase4/A4·C5: 기존 unsigned app/DMG 명령이 Tauri 옵션 뒤 Cargo에 `--locked --offline -j1`을 전달한다.
- 인수 기준: project-local CLI·arm64·app,dmg·no-sign·ci 옵션과 고정 출력 경로를 유지하고, Cargo 전달부 누락/위치 오류/병렬 값이면 직접 command 계약 테스트가 FAIL한다. 이 테스트는 실제 패키지 빌드 성공을 대체하지 않는다.

## 범위
- 기존 확장점: `scripts/unsigned_macos_release_runner.mjs::createUnsignedMacosTauriBuildCommand`와 `apps/desktop/tests/unsigned_macos_release_runner_tests.ts`의 정확한 args 검사. 이 두 파일과 영향 상태 문서만 변경한다.
- 제외: Native/runtime/전역 단축키/종료 처리/서명·notarization/OS 설정/새 경로·API·제품. 기존 bundle 제거·receipt·source drift·DMG identity 계약은 유지한다.
- 새 바이너리·Docker 자원을 만들지 않는 명령 생성 계약 작업이다. 실제 빌드·성능·package 인수는 후속 작업이다.

## 검증
- [x] RED: 기존 정확한 명령 테스트에 Cargo 전달부를 요구해 현재 누락을 검출한다.
- [x] GREEN: 최소 명령 변경 뒤 release runner 직접 suite와 실제 command 소비자 검사.
- [x] REVIEW: no-sign/고정 target·source/receipt/cleanup 계약과 실제 변경 범위, `git diff --check`.

## 결과
- 선행: task055 최신 Rust2672PASS/0FAIL·TS1099PASS/0skip/actual exit0, source cfe04e9bc744027bb581fa57d61fb1a68eb5f057eb7329f43cfa4a52d9531aa5/1440files. 이 작업의 스크립트/테스트 변화는 별도 source로 검증한다.
- 변경: 명령과 정확한 args 테스트에4개 argument만 추가했다. Project-local CLI·arm64·app,dmg·no-sign·ci와 고정 출력 경로 및 기존 cleanup/source/receipt/DMG 계약은 유지했다. Source index2개와 주요5문서/plan의 현재 상태만 동기화했고 기존 변경을 보존했다. Native/runtime/권한/종료/서명·OS 설정 변화는 없다.
- 검증: RED actual exit1/24PASS/1FAIL(`/tmp/cabinet-release-serial-command-red.log`)은 Cargo 전달부 누락만 검출했다. GREEN actual exit0/25PASS(`/tmp/cabinet-release-serial-command-green.log`), 직접 runner/probe/REST package smoke script/notices62PASS/0skip(`/tmp/cabinet-release-serial-command-consumers.log`). 공유 release gate 변경 뒤 전체TS2028 actual exit0/1099PASS/0FAIL/0skip(`/tmp/cabinet-release-serial-command-full-ts.log`). Source fingerprint48f72aff5965c0375beeecde3e023fe9f01ffa34d5f44caedb96873444df8c2f/1440files, `git diff --check` PASS.
- 자원/한계: 실제 app/DMG 빌드·실행 또는 Docker 자원을 만들지 않았다. Tests의 소유 임시 fixture는 finally cleanup한다. 기존 검증용 profile/Debug app 보존 예외와 release 성능·실제 unsigned package/restart·문서 인수는 남아 있다. 명령 테스트로 실제 artifact 또는 host 안정성을 인증하지 않는다.
- 다음: task057 Native current/history 조회의 release p95 인수. Task055 Rust2672PASS는 당시 Rust source에 귀속하며 이번 변경은 JS 도구/문서/테스트뿐이다. 실제 최신 package 인수는 계속 필수다.
