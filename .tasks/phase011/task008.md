# 작업 008: Local Bearer Credential Lifecycle Contract
Status: Completed

## 목표와 범위
- [x] personal-local REST/MCP bearer credential의 생성·검증·회전·폐기를 위한 transport-neutral port와 usecase 계약을 만든다.
- [x] secret을 Debug/display/output DTO·일반 파일 persistence에 노출하지 않고, revoke가 즉시 검증을 거절하도록 정한다.
- 제외: macOS Keychain 실제 adapter, HTTP listener, connection UI와 shared/OAuth identity

## 방법 선택
- 현재 순간: P3 public v2 schema는 bearer auth를 선언하고 audit adapter는 준비됐지만, credential lifecycle의 local secure-store contract와 immutable generation 경계는 없다.
- 대상 언어·실행 단위: Rust domain/ports/usecases contract tests
- 지배적 위험: token secret이 DTO/debug/error/파일 저장 경로에 유출되거나 rotation/revoke가 stale credential을 허용하는 것
- 선택한 방법론·패턴: TDD opaque secret handle + secure-store port + explicit lifecycle outcome; fake secure store로 rotation/revoke contract 검증
- 검증 근거·종료 기준: generate/verify/rotate/revoke, unavailable store, secret redaction과 old-token denial usecase tests가 통과한다.

## 검증
- [x] RED: rotation/revoke/unavailable/redaction contract tests
- [x] GREEN: transport-neutral credential lifecycle port/usecase
- [x] REFACTOR: secret boundary와 stable error 정리
- [x] DOCS: affected source indices 갱신
- [x] REVIEW: HTTP/MCP/Keychain/filesystem type가 inner layer에 들어가지 않는지 확인

## 결과
- 변경: opaque bearer secret/reveal, generator/store ports와 rotate/verify/revoke usecase를 추가했다. reveal은 successful store replacement 뒤에만 생성되고 Debug는 redacted다.
- 테스트: local bearer lifecycle tests PASS (2)
- 문서: ports/usecases source indices 갱신
- 위험/다음: macOS secure-store adapter와 listener state machine은 후속 task
