# 작업 100: One-Time Local REST Client Copy
Status: Completed

## 목표와 범위

- [x] Settings에서 실제 loopback endpoint와 즉시 표시된 bearer를 명시적으로 복사할 수 있게 한다.
- [x] 복사 실패는 token 재노출·저장·로그 없이 사용자 상태로만 처리하고 hide/route leave는 token을 제거한다.
- 제외: clipboard read/history, browser storage, MCP, remote/shared settings.

## 방법 선택

- 현재 순간: Settings route와 one-time state는 있으나 client 정보를 전달할 copy action이 없다.
- 대상 언어·실행 단위: desktop TypeScript UI boundary and injected clipboard writer.
- 지배적 위험: token을 clipboard history/state/log에 보관하거나 non-loopback 값을 복사하는 일.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; explicit write-only port and presentation callbacks.
- 검증 근거·종료 기준: endpoint/token copy가 explicit state에서만 writer를 호출하고 failure/route leave가 token을 보존하지 않는다.

## 검증

- [x] RED: write-only client copy module과 panel action의 결손을 확인했다.
- [x] GREEN: injected browser clipboard writer와 endpoint/token explicit callbacks를 연결했다.
- [x] REFACTOR: copy result를 controller state transition으로 통합하고 route leave clear를 재사용했다.
- [x] DOCS: desktop source index와 task/state.
- [x] REVIEW: clipboard read/history/storage/log/MCP가 없다.

## 결과

- 변경: valid visible endpoint/token만 write하는 browser boundary와 copy feedback action을 추가했다.
- 테스트: `node --experimental-strip-types --test ...` -> PASS (20); `node scripts/build_desktop_assets.mjs` -> PASS.
- 문서: `apps/desktop/src/source.md`.
- 위험/다음: hide/quit/restart, bind failure, revoked token UI lifecycle evidence가 남았다.
