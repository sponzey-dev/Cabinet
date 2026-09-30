# 작업 004: 기술·조사 문서와 source index 계약 정합성
Status: Completed

## 목표와 범위
- [x] Phase 2: 연구/ADR/native 결정의 역사와 현재 계약을 구분하고 라이선스 원문을 보존한다.
- [x] source index 13개의 참조 경로와 변경 범위 검사 책임을 대조해 확인된 과장만 수정한다.
- 제외: 새로운 코드 기능, 모든 private symbol 문서화, 과거 archive 본문 재작성.

## 방법 선택
- 현재 순간: 주요 상태 문서는 통일됐으나 MD-RESEARCH의 과거 120초 제약·scripts index의 검사 범위가 현재 상태로 오인될 여지가 있다.
- 대상 언어·실행 단위: Markdown, 제한된 source/test 계약 대조.
- 지배적 위험: 과거 결정 수정으로 역사 훼손 또는 index가 구현보다 강한 안전 보장을 주장.
- 선택한 방법론·패턴: 날짜/소유 문서 참조로 구분; source/tests 직접 확인 후 문구 최소 정정.
- 검증 근거·종료 기준: 경로·glob·링크 해석, 실제 검사 범위 대조, 라이선스 동일 hash, targeted diff.

## 검증
- [x] BASELINE: 기존 index의 `*_importer.rs` 일치 파일 없음; icon/provenance 설명이 실제 검사보다 강함. 복원 projection 실패 test는 post-commit 상태임을 확인.
- [x] GREEN: 13 indexes·279 path/glob·9 상대 링크 PASS. 법적 문서 SHA-256 불변.
- [x] REFACTOR: Not required: runtime 변경 없음.
- [x] DOCS: 역사/현행 참조, 검사 범위에 맞는 indexes, PROJECT REQ-06·MVP_RELEASE·plan F7 검증 gap 반영.
- [x] REVIEW: 과거/법적 원문 보존·공백·범위 검사 PASS; plan lint/size 상한 PASS.

## 결과
- 변경: 조사/ADR 날짜 경계, 코드 존재와 제품 인증 구분, 존재하지 않는 index pattern 제거. 복원 계약은 완화하지 않음.
- 테스트: read-only path/link 검사 PASS; git diff --check PASS; 제품 테스트 미실행.
- 문서: RESEARCH/MD-RESEARCH/TECHNICAL_DECISIONS/NATIVE-DEPENDENCY-GATE, scripts·desktop tests·adapters·server indexes, PROJECT/MVP_RELEASE/plan.
- 위험/다음: source.md도 release input이므로 변경 뒤 task024 fingerprint를 현재 소스라고 주장하지 않는다.
