# Task 027. Native Graph preference v3 영속화

## Goal
- [x] native DTO와 file adapter가 v3 global/local preference를 원자적으로 저장한다.
- [x] 기존 v1/v2 파일을 읽어 v3로 반환하되 원본 손상 없이 다음 저장에서 교체한다.
- [x] corrupt/unsafe 값은 저장하지 않고 안정적인 error code를 반환한다.

## Context
- [x] Task 026에서 TypeScript v3 parser와 mode isolation이 검증됐다.
- [x] Native command는 아직 schema v2 DTO만 받아 v3 저장 요청과 호환되지 않는다.
- [x] 앱 재시작 후 mode별 복원을 보장하려면 boundary DTO를 즉시 맞춰야 한다.

## Scope
- [x] Rust DTO/parser/default를 TypeScript v3 계약과 동형으로 변경한다.
- [x] v1/v2 JSON read migration과 v3 atomic save/readback을 테스트한다.
- [x] Tauri transport 계약 테스트에서 v3 round trip을 검증한다.
- [x] Settings panel과 renderer 적용은 후속 태스크로 넘긴다.

## TDD
- [x] RED: v3 DTO와 필드 부재로 Rust test compile failure를 확인했다.
- [x] GREEN: DTO/parser/storage 변경으로 Rust 4/4와 TS 11/11을 통과시켰다.
- [x] REFACTOR: mode validator와 legacy migration을 별도 함수로 분리했다.

## Architecture And Policy
- [x] 파일 I/O는 native preference adapter 경계에만 둔다.
- [x] 별도 설정 파일 편집이나 환경 변수는 추가하지 않는다.
- [x] 저장은 temp file과 rename을 사용하고 실패 시 기존 파일을 보존한다.
- [x] 민감 정보가 없으며 사용자-facing 내부 path를 노출하지 않는다.

## Validation
- [x] Rust native preference 테스트 4/4가 통과했다.
- [x] TypeScript transport/preference 테스트 11/11이 통과했다.
- [x] desktop asset build와 touched Rust file format check가 통과했다.

## Completion
- [x] 변경: Rust v3 DTO, mode/group/display/force 검증, legacy migration.
- [x] 검증: Rust 4/4, TS 11/11, asset build PASS.
- [x] 다음: 공통 settings panel을 최우선 작업으로 결정했다.
