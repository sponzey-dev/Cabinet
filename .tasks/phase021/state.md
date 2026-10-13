# 개발 루프 상태
Status: Active
목표: current Document/Canvas 참조가 없는 첨부 원본만 안전하게 명시 삭제한다.
현재 작업: task010
현재 상태: Phase 2 진행 중. Exact Search identity reader는 complete absence와 index read failure를 분리한다.
다음 작업: preview 대신 command 시점의 current refs/version 재검증, reservation과 delete/readback/recovery 순서를 fake ports로 보장한다.
마지막 검증: task009 Search presence 1/1, work repository 1/1; task008 recovery lifecycle 8/8; rustfmt PASS.
문서 동기화: task010에서 `crates/cabinet-usecases/src/source.md` 갱신.
차단 요인: 없음
