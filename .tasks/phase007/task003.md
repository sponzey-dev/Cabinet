# 작업 003: 안전한 node 표시 모델 계약
Status: Completed

## 목표와 범위
- [x] document, unresolved link, attachment, external link는 upstream presenter가 만든 명시적 표시 이름만 renderer model에 수용한다.
- [x] 비어 있거나 internal node key와 같은 label을 renderer model 경계에서 거부한다.
- 제외: React/Sigma 적용, context action UI, query DTO 변경

## 선행 결과
- Task 001과 002에서 interaction/capability와 renderer event/command 계약을 고정했다.
- Phase 1의 남은 실패 기준은 visible presentation의 internal key fallback 금지다.

## 검증
- [x] RED: 안전한 제목, 비어 있는 제목 fallback, 내부 식별자 비노출 테스트의 예상 실패 확인
- [x] GREEN: 기존 display presenter를 재사용하고 renderer model boundary validator만 최소 구현
- [x] REFACTOR: locale/UI/vendor 의존 없이 surface 공통 사용 가능한지 확인
- [x] DOCS: Not required - UI wiring 전 내부 계약만 추가
- [x] REVIEW: source identity와 visible label이 분리되고 원본 경로가 결과에 없는지 확인

## 결과
- 변경: topology renderer model이 빈 label 또는 identity와 같은 label을 거부하도록 경계를 강화했다.
- 테스트: 예상 실패 1건을 확인한 뒤 Phase 1 공통 계약 회귀 31개 통과
- 문서: Not required
- 위험/다음: Phase 1 계약은 완료했지만 실제 Sigma/React 동작은 Phase 3 범위다. 다음은 Phase 2 전역 graph snapshot 계약이다.
