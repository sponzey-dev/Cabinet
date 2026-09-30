# 작업 005: third-party license 원문 대체 오류 차단
Status: Completed

## 목표와 범위
- [x] Phase 3/F2: license 이름만 같은 타 패키지의 텍스트를 원문으로 인정하지 않는다.
- [x] npm 설치 identity와 Cargo locked metadata에 연결된 package 원문·digest를 사용하며 미확인/누락은 fail closed 한다.
- 제외: 배포 라이선스 조건 변경, 법률 적합성 판단, 불명확한 네트워크 원문 자동 수집.

## 방법 선택
- 현재 순간: 타 package fallback 제거; 실제 npm 3개/Cargo 25개는 자체 원문이 없어 고정 upstream 출처 확보 전 build가 실패한다. LICENCE 철자 1개는 수집 가능해졌다.
- 대상 언어·실행 단위: Node tooling `third_party_notice_builder.mjs`와 TypeScript contract tests.
- 지배적 위험: 테스트 통과를 위해 임의 원문을 복사하거나 실제 generated resource를 테스트가 덮어씀.
- 선택한 방법론·패턴: isolated fixture/output 경계와 출처 누락 RED → 최소 fail-closed 구현; 의존성의 실제 누락 분포부터 확인.
- 검증 근거·종료 기준: missing/mismatched package/version·타 package same-license 거부, valid source의 deterministic output·safe path·오류 테스트 통과.

## 검증
- [x] RED: 8개 실패 — same-license fallback, npm identity 3종, symlink/path traversal, LICENCE/provenance.
- [x] GREEN: notice tests 10/10 PASS, deterministic 원문/file/digest와 실패 시 기존 output 보존.
- [x] REFACTOR: Not required: 기존 collector 경계 내 최소 변경.
- [x] DOCS: scripts/test indexes, README/MVP_RELEASE의 실제 검사와 unresolved source 명시.
- [x] REVIEW: isolated fixture/output·고정 error code·resolved path 경계·공백 검사 PASS. 법적 조건 변경 없음.

## 결과
- 변경: unrelated fallback 제거, lock↔installed npm identity, package-relative source/SHA-256, realpath containment, LICENCE 지원.
- 테스트: `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/third_party_notice_builder_tests.ts` → 10 PASS; whitespace PASS.
- 문서: scripts/test source.md, README, MVP_RELEASE 동기화. 실제 build는 아직 통과 주장하지 않는다.
- 위험/다음: DOC-05 후 Phase 3 후속 task에서 28개 누락 package/version의 immutable upstream 증거를 확보한다. 임의 원문 대체·네트워크 자동 수집 금지.
