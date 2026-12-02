# 작업 022: 제공된 clean Mac에서 Phase 6 설치 승인
Status: Partially Completed

## 목표와 범위
- task020 release receipt가 가리키는 동일 DMG를 사용자 제공 clean Mac에서 검증하고 Phase 6 환경·설치·GUI gate를 진행한다.
- 인증 전 SSH host key를 clean Mac 자체에서 확인된 지문과 대조한다. 검증 전에는 인증·복사·원격 명령을 수행하지 않는다.
- 검증 후 읽기 전용으로 macOS 버전, 아키텍처, 개발 도구/외부 의존성 부재와 디스크 여유를 확인한다.
- 환경이 맞으면 같은 receipt artifact를 검증한 뒤 계획된 설치 및 사용자 GUI acceptance를 진행하고, 개인 정보·경로·credentials는 기록하지 않는다.
- 제외: `.env` 값 출력/변경, `.env` 권한 변경, MCP 작업, DOC-09 Git-engine 범위 결정·구현, artifact fingerprint 입력 변경.

## 방법 선택
- 현재 순간: Phase 5 local gates와 task021 문서 동기화는 완료. 사용자가 `.env` 내 clean Mac 접속 정보 위치를 알려줬다.
- 보안 기준: strict SSH host-key 검증에서 아직 신뢰되지 않은 host로 접속이 거부됐다. network 제시 지문을 Mac 자체 지문과 out-of-band 대조한 후에만 strict 검증 접속을 허용한다.
- 대상 언어·실행 단위: 환경 검증, artifact identity 확인, 설치/GUI acceptance 및 release evidence 문서 동기화. 제품 소스 변경은 실패 원인이 재현될 때만 별도 task로 분리한다.
- 지배적 위험: 사용자 credential/host identity 노출, 개발자 Mac 검증을 clean-machine 사용자 승인으로 잘못 기록, current receipt와 다른 artifact 사용.
- 종료 기준: machine preflight pass, task020와 동일 artifact 확인, 가능한 Phase 6 gate의 결과·미실행 항목 구분 기록, 관련 문서 동기화와 diff 검증. 사용자 입력/GUI gate를 직접 완료할 수 없는 경우 성공으로 주장하지 않고 정확한 남은 조치 기록.

## 진행
- [x] 로컬 `.env`에서 설정 key 존재 여부와 파일 권한만 확인; 값은 출력하지 않음.
- [x] 사용자 요청 후 SSH 연결: standard first-use host-key 등록을 사용했고, 후속 연결은 `StrictHostKeyChecking=yes`로 확인.
- [x] 현재 로컬 source/app/DMG receipt를 read-only verifier로 재검증; PASS. rebuild하지 않음.
- [x] 원격 read-only macOS/architecture/dependency/GUI/disk preflight.
- [x] 사용자가 현재 Mac의 non-clean GUI diagnostic 계속 진행을 승인; clean-machine gate는 별도 미충족으로 유지.
- [x] 원격에 전달한 artifact의 SHA-256이 task020 receipt와 일치함을 검증.
- [x] Finder를 통해 `/Applications`에 설치하고 설치 bundle이 동일 DMG app이며 1.0.0임을 검증.
- [x] 격리 `/tmp` profile에서 task020 packaged UI initial smoke 실행; 실제 viewport 1440×801 대 요청 1440×900 mismatch 기록.
- [x] task023 수정 fresh receipt 설치; initial/restart 통과, REST는 `REST_CREDENTIAL_PREPARATION_FAILED`로 실패.
- [ ] 실제 사람 입력/IME/file dialog 및 사용자 승인. 현재 target은 developer tools/Git가 있어 clean-machine gate를 충족하지 못한다. 사용자는 당분간 다른 컴퓨터 검증이 필요 없다고 요청했으므로 이 gate는 미완료 상태로 유예하며, scope가 다시 열릴 때만 별도로 재개한다.
- [x] 최신 상태·artifact outcome을 task023, `.tasks/plan.md`, state/context, `MVP_RELEASE.md`, `PROJECT.md`, `README.md`, `SCHEDULE.md`에 동기화.

## 현재 결과와 다음 단계
- 사용자가 SSH 접속을 지시한 후 first-use key 등록으로 연결했고, 후속 요청은 strict host-key checking을 사용했다. 비밀번호/호스트/계정 값은 출력하지 않았다.
- Preflight: macOS 26.6.2, arm64, developer tools present, Git present, Homebrew/Node/Cargo absent, GUI session available, disk free 418,714 MB.
- 이 환경은 계획의 clean baseline을 충족하지 않아 정식 clean-machine evidence로 쓸 수 없다. task020 artifact initial smoke는 native chrome 때문에 actual 1440×801을 반환했다. task023은 fixture mode에서만 native chrome을 제거했고, latest receipt install의 initial/restart는 통과했다. REST는 credential preparation 단계에서 실패했으며 secret/raw OS error는 노출하지 않았다. Developer tools/Git 존재는 앱의 의존성 판정이 아니라 clean environment 인증 제외 조건이다.
- 현재 설치 app은 `/Applications`에 남아 있다. 기본 app-data dir는 사전 absent였고 smoke data는 격리 `/tmp` profile에만 생성했다.
- 최초 disk formatter의 `free_mb=0` 출력은 quoting 오류였으며 결과로 쓰지 않는다. `df -Pk /` 출력에서 available block을 독립적으로 다시 파싱한 418,714 MB만 사용한다.
- 당시 다음 단계는 task023에서 사용자 GUI/login Keychain 문맥으로 REST를 재시도하는 것이었다. 이후 task023~027이 더 최신 local artifact를 검증했고, 사용자가 다른 컴퓨터 검증은 당분간 불필요하다고 명시했다. 따라서 원격 REST retry, clean-machine 설치와 실제 사람 GUI acceptance는 현재 진행 작업이 아니라 유예 gate이며, 완료로 간주하지 않는다. 최신 로컬 automated evidence는 task027과 `MVP_RELEASE.md`에 기록한다. 현재 실행 중인 앱은 실제 사용자 workspace이므로 synthetic smoke 외에는 문서/설정 쓰기 테스트를 하지 않는다.
- `.env` 권한은 `0644`로 확인됐다. credential 값은 출력·기록하지 않았고 파일 권한도 변경하지 않았다.
