# 작업 099: Local REST Settings Route Wiring
Status: Completed

## 목표와 범위

- [x] Settings route에서 personal-local REST 상태를 조회하고 enable/rotate/disable을 typed Tauri transport로 실행한다.
- [x] route를 떠나거나 status/disable을 받으면 token을 즉시 제거하고, 일반 설정·MCP를 노출하지 않는다.
- 제외: clipboard write, token persistence, MCP, remote/shared settings.

## 방법 선택

- 현재 순간: pure panel/controller와 native command는 있으나 Settings route와 사용자 진입점이 없다.
- 대상 언어·실행 단위: desktop TypeScript route/controller/React UI boundary.
- 지배적 위험: token의 재표시·장기 보관 또는 기존 일반 설정 범위의 우발적 활성화.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; pure route transition 및 injected typed transport.
- 검증 근거·종료 기준: Settings 진입 시 status readback, explicit lifecycle actions, route leave token clear를 tests로 고정한다.

## 검증

- [x] RED: shell Settings/global route와 runtime/page module failure를 확인했다.
- [x] GREEN: non-primary route surface와 typed lifecycle action controller를 연결했다.
- [x] REFACTOR: stale lifecycle response를 request sequence로 무효화하고 route leave token teardown을 고정했다.
- [x] DOCS: desktop source index와 task/state.
- [x] REVIEW: no storage/clipboard/log/MCP or generic settings exposure.

## 결과

- 변경: Settings route, local REST-only entry control, typed runtime/controller, action contracts를 추가했다.
- 테스트: `node --experimental-strip-types --test ...` -> PASS (62); `node scripts/build_desktop_assets.mjs` -> PASS.
- 문서: `apps/desktop/src/source.md`.
- 위험/다음: endpoint/token one-time copy와 hide/quit/restart credential lifecycle evidence가 남았다.
