# 작업 007: 누락 license의 버전 고정 upstream 증거
Status: Completed

## 목표와 범위
- [x] Phase 3/F2: package 자체 원문이 없는 28개 의존성을 정확한 버전·immutable upstream revision·원문 digest에 연결한다.
- [x] 검토된 로컬 증거만 사용하는 offline builder로 실제 locked resolution의 notices를 생성한다.
- 제외: generic same-license fallback, build 중 네트워크 조회, 법적 조건·dependency version 변경.

## 방법 선택
- 현재 순간: 실제 누락 npm 3/Cargo 25개에 version 고정 직접 원문 또는 package 선언과 참조 표준 본문을 연결했다.
- 대상 언어·실행 단위: Node tooling, pinned provenance data·license assets, isolated tests.
- 지배적 위험: 동일 repo라도 다른 revision의 원문 또는 이름만 일치하는 패키지를 인정함.
- 선택한 방법론·패턴: Cargo 배포물 VCS/manifest와 npm version metadata → 공식 upstream immutable file 확인; manifest mismatch/missing/tamper RED → digest 검증 offline adapter.
- 검증 근거·종료 기준: package/version/license·revision·digest 일치, 변경/누락 거부, isolated contract tests, 실제 Node/Cargo 생성 성공과 source path 비노출.

## 검증
- [x] RED: pin 누락·identity/revision/integrity·payload 변조·선언 없는 표준 본문을 거부하는 fixture 실패.
- [x] GREEN: pinned offline loader·manifest·13개 digest-checked assets. isolated 22/22, 관련 JS 40/40, 실제 locked npm 230/Cargo 296 notice 생성 PASS.
- [x] REFACTOR: source validation을 `third_party_license_sources.mjs`로 분리; 재검증 완료.
- [x] DOCS: scripts/test indexes, README/MVP_RELEASE와 plan 상태 동기화.
- [x] REVIEW: official immutable upstream와 SPDX text, Cargo VCS/npm integrity 및 path/digest 대조; 법적 원문 hash 불변, 공백 검사 PASS.

## 결과
- 변경: 28 package pin, vendored 원문 13개, offline exact-resolution loader. 직접 원문 10개, upstream declaration+참조 표준 본문 18개.
- 테스트: focused 22/22, notice·runner·desktop build identity 40/40, 실제 생성 526 package block. 모든 asset SHA-256 일치.
- 문서: tooling·test index, README/MVP_RELEASE/plan 동기화.
- 위험/다음: notice 생성 통과는 법률 적합성·최종 package 검증이 아님. Phase 3 runner source/architecture/icon 및 payload 대조 필요.
