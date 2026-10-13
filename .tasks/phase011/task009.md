# 작업 009: macOS Keychain Secure-Store Adapter
Status: Completed

## 목표와 범위
- [x] `LocalBearerCredentialStore`를 macOS Keychain API 뒤에 구현하고 plaintext 파일·argv·로그에 secret이 남지 않게 한다.
- [x] Keychain unavailable/corrupt/revoke/restart 경로를 stable fail-closed error로 검증한다.
- 제외: HTTP listener, token UI, non-macOS implementation과 shared identity

## 방법 선택
- 현재 순간: task008이 secret-safe generator/store port와 lifecycle을 완료했다. `/usr/bin/security` CLI는 `-w`로 secret을 argv에 넣어야 하므로 사용 불가다.
- 대상 언어·실행 단위: macOS-targeted Rust adapter + macOS guarded adapter tests
- 지배적 위험: command-line/plaintext persistence로 token이 노출되거나 새 native dependency가 dual-license package gate를 어기는 것
- 선택한 방법론·패턴: Apple `Security.framework` API binding behind the existing port; target-specific dependency and fake native boundary for deterministic error/revoke tests
- 검증 근거·종료 기준: keychain write/match/revoke/restart semantics와 unavailable error tests가 통과하고 Cargo license/package evidence가 MIT OR Apache-2.0으로 기록된다.

## 검증
- [x] 조사: `security-framework` 3.7.0은 Apple Security.framework/Keychain binding이며 MIT OR Apache-2.0; CLI argv 방식은 제외
- [x] RED: fake boundary가 없음을 컴파일 실패로 확인하고 missing/unavailable/corrupt contract test를 추가
- [x] GREEN: Security.framework boundary 뒤의 macOS targeted secure-store adapter와 lifecycle tests 구현
- [x] REFACTOR: native error를 missing/Unavailable로 분리하고 malformed stored bytes를 `CorruptedStore`로 fail closed
- [x] DOCS: `crates/cabinet-adapters/src/source.md`에 Keychain adapter 경계 추가
- [x] REVIEW: adapter에 CLI, filesystem, log/audit/debug 출력이 없고 focused diff check 통과

## 결과
- 변경: generic native boundary, Security.framework production boundary, stable read/write error mapping과 deterministic fake tests
- 테스트: `cargo test -p cabinet-adapters --lib macos_keychain_bearer_credential_store::tests --locked --offline` -> PASS (3); 전체 adapters suite는 unrelated `durable_projection_lists_newest_internal_candidates_first` failure (expected 2 records, actual 1)
- 문서: `crates/cabinet-adapters/src/source.md` 완료; 기존 target-specific `security-framework = 3.7.0` dependency 유지
- 위험/다음: Phase 0에서 desktop composition compile 기준선을 복구한다.
