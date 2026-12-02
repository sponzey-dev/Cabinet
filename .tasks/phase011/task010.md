# 작업 010: Desktop Clock Port Composition Baseline
Status: Completed

## 목표와 범위
- [x] desktop composition이 `EnqueueProjectionWorkUsecase`에 명시적 clock port를 주입해 컴파일한다.
- [x] signature가 변경된 deleted-work desktop projection integration test가 explicit fake clock으로 통과한다.
- 제외: REST/MCP runtime, UI 상태 문서, unrelated projection behavior 변경

## 방법 선택
- 현재 순간: desktop 두-인자 compile blocker는 재현됐고 explicit clock injection으로 해소했다. 이후 full shell에서 reference fanout storage failure 1건, projection runtime에서 FTS5/recovery failure 3건이 확인됐다.
- 대상 언어·실행 단위: Rust desktop Tauri composition과 projection command tests
- 지배적 위험: system time을 usecase에 직접 읽게 하거나 desktop adapter가 domain/usecase 규칙을 중복하는 것, 그리고 기존 projection recovery failure를 clock 변경의 결과로 오인하는 것
- 선택한 방법론·패턴: TDD characterization 후 composition root의 clock port DI 최소 wiring
- 검증 근거·종료 기준: 두-인자 failure를 재현하고 desktop shell compile 및 updated deleted-work integration이 통과한다. 별도 projection failure의 원인을 source/test로 분리해 baseline 회귀 task로 이관한다.

## 검증
- [x] RED: current desktop shell compile failure 재현
- [x] GREEN: explicit clock port 주입과 deleted-work integration compile/pass
- [x] REFACTOR: 최소 composition-only 정리와 재검증
- [x] DOCS: Not required — desktop shell 책임·public contract 변화 없이 composition dependency만 명시화
- [x] REVIEW: outer desktop boundary에서만 system clock을 읽고 usecase에는 port만 전달함을 확인

## 결과
- 변경: `DesktopProjectionWorkClock` adapter와 explicit usecase injection, integration fake clock
- 테스트: `cargo test -p cabinet-desktop-shell --locked --offline` -> compile PASS, test FAIL (reference fanout 1); `--test projection_runtime_tests` -> updated deleted-work PASS, unrelated FTS5/recovery FAIL (3)
- 문서: Not required: desktop shell 책임·public contract 변화 없이 composition dependency만 명시화
- 위험/다음: reference fanout과 FTS5/recovery failures는 occurred-at metadata와 durable identity equality의 별도 adapter bug로 task011에서 복구한다.
