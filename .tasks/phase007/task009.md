# 작업 009: Opaque Global Graph continuation token codec
Status: Completed

## 목표와 범위
- [x] validated continuation state를 versioned opaque string으로 encode/decode한다.
- [x] 손상, 과대 token, schema 불일치와 다른 workspace 재사용을 fail closed 처리한다.
- 제외: Tauri DTO/runtime wiring, UI pagination

## 선행 결과
- Task 008에서 serde 없는 pure continuation state export/restore를 완료했다.
- 문자열 직렬화와 checksum은 adapter 경계에만 둔다.

## 검증
- [x] RED: deterministic round-trip, plaintext 비노출, tamper/wrong workspace/oversize 거부 테스트의 예상 실패 확인
- [x] GREEN: bounded versioned JSON payload, hex encoding과 checksum 최소 구현
- [x] REFACTOR: usecase/domain에 serde/encoding 의존성이 유입되지 않는지 확인
- [x] DOCS: Not required - transport wiring 전 내부 adapter만 추가
- [x] REVIEW: token 원문을 로그나 사용자-facing DTO label로 출력하는 코드가 없는지 확인

## 결과
- 변경: versioned hex JSON payload와 SHA-256 checksum을 사용하는 bounded codec을 adapter에 추가했다.
- 테스트: missing module RED 확인 후 token 3개와 snapshot adapter 2개 통과
- 문서: Not required
- 위험/다음: token은 무결성 checksum이며 비밀화 수단이 아니다. UI/log에 출력하지 않는 계약을 유지한다.
