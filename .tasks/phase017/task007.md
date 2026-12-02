# 작업 007: Markdown diff query와 결정적 line alignment
Status: Completed

## 목표와 범위
- [x] current↔version과 version↔version 비교가 입력 mode/target을 혼동하지 않는다.
- [x] 중간 삽입·삭제 뒤 동일한 후속 줄을 변경으로 오인하지 않고 Unicode·긴 줄에서도 결과가 결정적이다.
- 제외: restore 적용/복구 흐름, diff UI 재설계, 성능 목표 상향.

## 방법 선택
- 현재 순간: `crates/cabinet-usecases/src/source.md`의 diff contracts는 `similar::Algorithm::Myers` sequence alignment를 사용한다. Existing suites cover middle insertion, repeated-line reconstruction, deletion/replacement, Unicode/long lines, deterministic output, explicit current↔version/version↔version reads and no pointer writes; focused revalidation is still needed for this source.
- 대상 언어·실행 단위: Rust diff usecase/adapter plus desktop presentation boundary; 필요한 경우 기존 line-sequence diff module.
- 지배적 위험: 새 source에서 비교 mode authority 또는 sequence alignment 회귀를 놓쳐 후속 정상 줄을 연쇄 변경으로 표시할 수 있다.
- 선택한 방법론·패턴: TDD characterization로 current↔version/version↔version 및 insertion alignment를 고정하고, 알고리즘 변경은 필요한 최소 범위에 한정한다.
- 검증 근거·종료 기준: empty/equal/insert/delete/title/Unicode/long-line fixtures에서 안정적인 hunks와 명시 비교 target을 얻고 focused usecase/runtime/UI tests를 통과한다.

## 검증
- [x] RED/BASELINE: 기존 Myers alignment, explicit target-read와 no-write coverage를 확인; 새 failing contract나 gap은 없었다.
- [x] GREEN: 기존 sequence algorithm과 current/version query modes가 인수 기준을 충족했다; production change 불필요.
- [x] REFACTOR: 불필요; algorithm/query/storage boundaries were already explicit and tested.
- [x] DOCS: `PROJECT.md` REQ-05에 current-source focused diff evidence를 추가했다.
- [x] REVIEW: focused suites 92/92 PASS; `git diff --check` PASS.

## 결과
- 변경: production code 없음; 기존 regression contract를 current source에서 재검증했다.
- 테스트: usecase diff/query/authoritative suites 20/20; Tauri diff runtime 8/8; desktop diff/controller/transport/presentation/workbench 64/64 PASS.
- 문서: `PROJECT.md` REQ-05에 비교 mode, line alignment, Unicode/long-line evidence와 package/performance scope를 기록.
- 위험/다음: performance package measurement와 human UI review는 미실행; task008 guarded append restore and restart readback부터 진행.
