# 작업 035: P1 direct-dependency license inventory
Status: Completed

## 목표와 범위
- [x] P1 scorecard에 필요한 direct Rust/desktop dependency license evidence를 현재 manifest와 lockfile 기준으로 수집한다.
- [x] project license의 부재와 owner decision이 필요한 지점을 명확히 분리한다.
- 제외: 법률 자문, 프로젝트 라이선스 선택·게시, dependency 교체, package 배포.

## 방법 선택
- 현재 순간: P1 계획은 선택 엔진의 license/Rust/macOS compatibility evidence를 요구하지만, package gate와 project license decision은 아직 없다.
- 대상 언어·실행 단위: Cargo manifest/lockfile와 desktop package manifest의 direct dependency metadata.
- 지배적 위험: transitive dependency 추정이나 비공식 기억을 license evidence로 오인하거나, 기술 작업이 법적 선택을 대신하는 것.
- 선택한 방법론·패턴: manifest-first inventory, registry metadata where locally available, unknown/failure explicit.
- 검증 근거·종료 기준: source fingerprint와 command을 남긴 direct dependency inventory, unresolved owner decisions, P1 plan/status impact.

## 검증
- [x] RED: Cargo workspace declares `license = "UNLICENSED"`; root `LICENSE` is GPLv3 text, but no manifest or project statement applies it. These are contradictory distribution signals, not an implicit GPL decision.
- [x] GREEN: direct evidence captured from `cargo metadata --locked --offline --format-version 1 --no-deps`, `Cargo.lock`, local registry manifests, and `package-lock.json`. Selected `rusqlite 0.40.2` is MIT; optional candidate `tantivy 0.26.1` is MIT; current direct desktop JS dependencies resolve to MIT except `lucide-react` ISC; Tauri components resolve to Apache-2.0 OR MIT.
- [x] REFACTOR: Not required; code/manifests remain untouched pending owner decision.
- [x] DOCS: README now states the conflicting project signals and adds selected/candidate search-crate facts.
- [x] REVIEW: this is direct-dependency inventory only, not legal clearance, package compliance, or a transitive-dependency audit.

## 결과
- 변경: README factual license inventory clarification; no project license selected or published.
- 테스트: reproducible metadata and lockfile inventory commands completed; `git diff --check -- README.md .tasks/task035.md .tasks/state.md` will be run after state update.
- 문서: README third-party section updated; task/state records direct evidence and explicit owner boundary.
- 위험/다음: before external package distribution, the copyright owner must choose the project license and align `Cargo.toml`, `LICENSE`, package metadata, and notices. Continue technical P1 correctness independently with active/archived asset projection batch behavior.
