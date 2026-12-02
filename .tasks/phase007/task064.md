# 작업 064: full automated regression gate
Status: Complete

## 목표와 범위
- [x] 전체 Rust workspace test로 domain/usecase/adapter/native 계약을 검증한다.
- [x] 전체 desktop Node test와 production asset build를 검증한다.
- [x] architecture/configuration/package contract가 현재 변경을 허용하는지 확인한다.
- 제외: 수동 macOS UX 점검과 최종 기준 문서 동기화.

## 검증
- [x] RED: 실패한 suite와 안정 오류를 작업 결과에 기록한다.
- [x] GREEN: 회귀 원인만 최소 범위로 수정하고 관련 suite부터 통과시킨다.
- [x] REFACTOR: 성능 최적화가 graph identity, dispose, fallback 계약을 우회하지 않는지 확인한다.
- [x] DOCS: 완료된 명령과 결과를 기록한다.
- [x] REVIEW: 테스트 누락, 장기 실행 process, 개발용 로그가 남지 않는지 확인한다.

## 결과
- 변경: Canvas viewport query가 전체 record를 먼저 역직렬화하지 않고 bounded projection을 직접 읽도록 수정했다. legacy record는 corruption과 stale projection을 구분할 때만 decode한다. 위키링크 랭킹은 10,000개 후보 객체 생성·전체 정렬 대신 순위별 bounded index만 수집한다.
- 테스트: RED `canvas_performance_tests` p95 511.147ms, GREEN p95 0.948ms. RED wikilink suggestion p95 152.897ms, GREEN p95 19.745ms. `cargo test -p cabinet-desktop-shell` PASS. `/opt/homebrew/bin/cargo test --workspace --exclude cabinet-desktop-shell` PASS. 전체 TypeScript 1,056/1,056 PASS. `node scripts/build_desktop_assets.mjs` PASS.
- 문서: 전체 회귀 명령, 성능 RED/GREEN과 경계 최적화 근거를 이 작업 기록에 반영했다.
- 위험/다음: DevEnv cargo shim 대신 실제 Cargo를 사용해 검증했으며 제품 설정에는 영향이 없다. current source로 macOS release bundle과 packaged evidence를 다시 생성한다.
