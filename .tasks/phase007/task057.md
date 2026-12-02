# 작업 057: native packaged scale stage와 build identity
Status: Complete

## 목표와 범위
- [x] 일반/기존 smoke와 분리된 `ScaleEvidence` process stage를 추가한다.
- [x] scale stage에서만 검증된 source/app fingerprint를 immutable command response로 노출한다.
- 제외: frontend scale 실행과 report 제출 command.

## 검증
- [x] RED: 새 stage와 malformed fingerprint 거부에 대한 Rust 실패 테스트를 작성한다.
- [x] GREEN: mode enum, identity value와 Tauri read command를 최소 구현한다.
- [x] REFACTOR: 64자리 lowercase SHA-256 검증을 한 helper로 정리한다.
- [x] DOCS: 공개 제품 동작 변경 없음. 주요 문서 동기화는 불필요하다.
- [x] REVIEW: normal mode에서 identity가 비활성이고 runtime 환경 재조회가 없는지 확인한다.

## 결과
- 변경: `ScaleEvidence`, CLI entry, immutable fingerprint state/read command를 추가했다.
- 테스트: packaged contract 26/26, desktop binary 6/6, `cargo fmt --check` 기준 충족.
- 문서: Not required
- 위험/다음: frontend가 이 identity를 읽어 측정 report에 결합하고 native 종료 계약으로 제출해야 한다.
