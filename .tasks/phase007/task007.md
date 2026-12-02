# 작업 007: Local durable Workspace Graph snapshot adapter
Status: Completed

## 목표와 범위
- [x] current document와 graph projection 저장 상태에서 결정적 workspace revision/snapshot identity를 계산한다.
- [x] snapshot과 현재 revision이 일치할 때만 두 catalog reader를 위임하고 종료 verify를 제공한다.
- 제외: runtime/Tauri wiring, cursor serialization, desktop controller

## 선행 결과
- Task 005와 006에서 snapshot port 및 이를 소비하는 authoritative usecase를 완료했다.
- 기존 local document/projection reader를 재사용하고 filesystem 접근은 adapter 계층에만 둔다.

## 검증
- [x] RED: 동일 상태의 안정 revision, mutation 뒤 expired, 독립 cursor 위임, 손상/누락 mapping 테스트의 예상 실패 확인
- [x] GREEN: adapter 최소 구현과 explicit constructor injection
- [x] REFACTOR: usecase/domain에 filesystem/hash 구현이 유입되지 않는지 확인
- [x] DOCS: Not required - runtime wiring 전 내부 adapter만 추가
- [x] REVIEW: process env/global state/clock 추정 없이 deterministic snapshot을 계산하는지 확인

## 결과
- 변경: documents/base graph/Canvas relation tree를 hash하는 revision source와 pre/post read guard adapter를 추가했다.
- 테스트: missing module RED 확인 후 신규 2개, durable listing 1개, port contract 2개 통과
- 문서: Not required
- 위험/다음: full-content hash의 10k 성능은 미측정이다. runtime 연결 후 benchmark로 300ms 목표를 검증하고 marker 최적화를 결정한다.
