# 작업 003: FTS5·Tantivy 후보 실행 경계
Status: Completed

## 목표와 범위

- [x] FTS5와 Tantivy가 task002의 동일 synthetic fixture를 ingest/query할 수 있는 feature-gated candidate adapter contract를 만든다.
- [x] candidate runner와 engine-isolated process probe가 engine-independent relevance/visibility/page 결과 및 package/peak-memory/build/rebuild resource metrics를 typed aggregate output으로 반환한다.
- 제외: production composition, 선택 engine 확정, durable projection 또는 public DTO 변경.

## 방법 선택

- 현재 순간: bundled FTS5와 Tantivy 0.26.1 feature-gated runner가 동일 10k와 shared 100k synthetic fixture를 ingest/query하고 corpus permission distribution별 12개 batch gold source-kind outcome, canonical bounded first/deep page, delete/reinsert readback, missing-index detection 후 clean rebuild, isolated reader/writer lifecycle 및 ephemeral disk build/rebuild metrics를 반환한다. `p1-candidate-probe`는 engine-isolated macOS peak-memory와 locked dependency-footprint를 aggregate output으로 반환한다.
- 대상 언어·실행 단위: Rust `cabinet-platform` benchmark boundary, adapter dependencies와 focused candidate contract tests.
- 지배적 위험: 후보별 tokenizer/score/permission post-filter 또는 다른 input corpus를 동일 evidence로 잘못 비교하는 것.
- 선택한 방법론·패턴: TDD, feature-gated infrastructure adapter와 engine-neutral typed result; candidate 내부 query는 platform boundary에 격리한다.
- 검증 근거·종료 기준: 두 후보가 동일 corpus fixture의 12개 gold source-kind outcome과 canonical first/deep-page source kinds·opaque fingerprint, disk index bytes, initial/rebuild duration, engine-isolated peak-memory 및 locked dependency-footprint를 안전한 typed aggregate output으로 반환하며 raw score·path·body를 노출하지 않는 focused test를 통과한다.

## 검증

- [x] RED: feature 없는 `cargo test --features p1-candidates`가 실패하는 것을 확인하고 candidate runner test를 추가.
- [x] GREEN: bundled FTS5와 Tantivy 0.26.1 minimal adapter, local/shared corpus permission distribution별 12개 batch gold source-kind outcome, canonical bounded first/deep-page output, delete/reinsert readback, missing-index detection 후 clean rebuild, isolated reader/writer lifecycle, ephemeral disk index bytes/initial/rebuild duration 및 focused candidate tests.
- [x] REFACTOR: shared fixture record collection, gold outcome mapper, shared FTS5/Tantivy record insertion and query helpers, SQLite transaction으로 engine plumbing과 benchmark write cost를 제한.
- [x] DOCS: source index에 process probe 경계를 동기화했다. `cargo info`로 selected `rusqlite 0.40.2`와 `tantivy 0.26.1`이 모두 MIT임을 확인했고, Tantivy Rust 1.86은 workspace Rust 1.94와 호환된다. locked/offline candidate lifecycle과 process probe가 통과했다. release shared 100k probe는 FTS5 `14` locked dependency packages/`79,364,096` peak-memory bytes, Tantivy `103` packages/`150,110,208` bytes를 기록했다. package count는 dependency-footprint proxy이지 installed-binary size 주장이 아니다.
- [x] REVIEW: 외부 service/manual config·core engine leak·raw query/body/path log가 없고 shared release claim을 추가하지 않았음을 확인.

## 결과

- 변경: `p1-candidates` feature에 temporary filesystem dependency, macOS process resource API와 Tantivy mmap capability를 한정하고, FTS5/Tantivy runner가 local 10k/shared 100k에서 one-index-build batch gold outcome, delete→query→reinsert readback, mandatory marker removal을 통한 corruption detection과 clean rebuild, barrier-coordinated isolated reader/writer lifecycle, ephemeral disk index의 record count/index bytes/initial·rebuild duration 및 engine-neutral canonical first/deep-page source kinds와 opaque fingerprint를 반환하게 했다. 별도 `p1-candidate-probe`는 각 후보를 새 child process에서 실행해 peak memory와 locked dependency-footprint package count를 안전한 aggregate output으로 반환한다.
- 테스트: locked/offline `p1_candidate_runner_tests` -> PASS (12); `p1_candidate_process_probe_tests` -> PASS (1); `p1-candidate-probe` unit -> PASS (1); `p1_candidate_fixture_tests` -> PASS (2); release locked/offline shared 100k probe PASS.
- 문서: `crates/cabinet-platform/src/source.md` 동기화 완료.
- 위험/다음: scorecard에는 latency p95와 candidate hard-gate evidence를 같은 fingerprint에서 기록해야 하며, 아직 engine 선택이나 production composition 변경은 하지 않는다.
