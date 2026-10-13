# 작업 023: Clean macOS 26 arm64 GUI acceptance

Status: Blocked

## 목표와 범위

- [ ] 개발 도구가 없는 clean macOS 26 Apple Silicon 환경에서 fresh unsigned DMG를 Applications로 설치한다.
- [ ] 실제 GUI로 first run, 문서 편집/IME, 첨부 dialog, Quick Capture, Graph/Canvas, backup/restore, REST, quit/relaunch를 승인한다.
- [ ] 같은 artifact receipt와 사용자 결과를 사용해 public release documents를 갱신한다.
- 제외: Gatekeeper 설정 변경, quarantine 제거, signing/notarization, public distribution, non-macOS release.

## 방법 선택

- 현재 순간: task022가 approved v1 icon과 fresh app/DMG package contract를 자동 검증했고 fresh packaged local REST smoke와 Rust workspace aggregate 재검증도 통과했다. 자동 smoke는 clean machine의 사람 입력, Finder 설치와 OS runtime 의존성 부재를 대체하지 않는다.
- 실행 주체: 실제 clean macOS 26 arm64 machine 또는 VM의 사용자. 자동화는 receipt와 existing package contracts까지만 담당한다.
- 환경 확인: 2026-09-23 사용자가 별도 Mac/VM이 없다고 확인했다. 환경 확보 전 설치·GUI 검증은 미실행으로 유지한다. 이는 완료 기준 면제나 검증 통과를 뜻하지 않는다.
- 증거 계약: 아래 task024 첨부 미리보기 수정 build receipt의 DMG를 사용하고, 각 checklist 결과·실패 요약만 기록한다. document content, 사용자 절대 경로, credentials, Gatekeeper bypass 방법은 기록하지 않는다.

## 설치 대상

- 파일: [Sponzey Cabinet_1.0.0_aarch64.dmg](<../target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg>)
- 릴리스: unsigned `1.0.0-rc.1`, bundle `1.0.0`/build `1`, macOS 26 Apple Silicon.
- DMG SHA-256: `e23999e3bc3843974115000f1ca48ee98cff4ee6355f6d6999a34286399e59af`
- Build source fingerprint: `ec1ab9d31500b2e9d206b0d3bdce05a80c0ec54ece7d9c16e80a5db00b04e752`
- 2026-09-23 task024: 첨부 미리보기 수정 뒤 fresh unsigned app/DMG와 DMG app identity 검증 통과. 관련 테스트 114/114, built CSS 실제 browser 8/8 통과. 이전 전체 회귀·packaged REST 결과는 이전 source의 근거다. 이후 rebuild하면 새 receipt로 이 항목과 수동 검증을 갱신한다.

## 사용자 실행 체크리스트

1. fresh DMG를 열어 앱을 Applications로 복사하고, Finder에서 앱을 실행한다. unsigned 경고가 나타나면 사용자의 명시적 open만 사용한다.
2. first run 뒤 새 workspace와 문서를 만들고 Korean IME 포함 편집·저장·재시작 readback을 확인한다.
3. attachment dialog, Quick Capture, Graph, Canvas text edit, backup/restore, local REST enable/search/read/disable를 각각 실행한다.
4. 앱을 종료하고 다시 열어 문서·첨부 association·Canvas 변경과 backup/restore 결과가 유지되는지 확인한다.
5. 통과/실패와 재현 가능한 비민감 요약을 전달한다. 실패면 해당 항목만 TDD로 재개한다.

## 결과 전달 양식

실행하지 않은 항목은 `미확인`으로 남긴다. 현재 모든 GUI 결과는 미확인이다.

```text
환경: macOS 버전 / Apple Silicon / 별도 Mac 또는 VM
개발 도구 없는 초기 환경: 예·아니오·미확인
설치 파일: 위 DMG와 동일·다름·미확인
Applications 설치·첫 실행: 통과·실패·미확인
한글 편집·저장·재시작: 통과·실패·미확인
첨부 / Quick Capture / Graph / Canvas 편집: 각각 결과
백업·복원 / REST 켜기·검색·읽기·끄기: 각각 결과
종료·재실행 후 데이터 유지: 통과·실패·미확인
문제: 발생 항목과 화면 증상만 기록
```

## 검증

- [ ] 자동 선행 조건: task024 fresh package·관련 회귀는 통과했다. 이전 TypeScript 976/976, Rust workspace 및 packaged REST pass는 이전 source의 근거로 보존하고 최종 RC 승인 시 영향받는 gate를 같은 artifact 기준으로 확인한다.
- [ ] GUI acceptance: 위 checklist의 clean-machine 결과.
- [ ] DOCS: same-receipt evidence에 근거한 README/PROJECT/ROADMAP/MVP_RELEASE/SCHEDULE 동기화.

## 결과

- 변경: task022 이후 fresh package와 packaged local REST smoke를 새로 실행했다.
- 테스트: `scripts/run_unsigned_macos_rest_package_smoke.sh` -> PASS (`source_fingerprint=b467ce7a…`, local REST enable/search/read/disable). 초기 `cargo test --workspace --locked --offline`의 MCP stdio process 단발 실패는 focused 4/4 PASS였고, 출력 보존 wrapper로 다시 실행한 full aggregate도 exit 0 PASS였다.
- 문서: public release documents는 clean-machine GUI와 full aggregate evidence 뒤 갱신한다.
- 위험/다음: task024 수정본으로 설치 대상이 갱신됐다. clean-machine Finder 설치·실사용 GUI는 미확인이며, 환경 확보 후 최종 RC gate와 문서 마감을 재개한다.
