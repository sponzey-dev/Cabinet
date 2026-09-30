# 개발 루프 상태
Status: Active
목표: macOS 로컬 앱에서 공유 첨부·문서 복원·백업/복구 후 데이터 보존을 보장한다.
현재 작업: task002
현재 상태: task001 기준선 완료: usecase/adapter 전체 crate exit 0, 관련 native target 56/56 통과. 단계별 구현은 검증됐으나 결합된 두 문서 공유 asset→restore→backup round-trip oracle은 없다.
다음 작업: 공용 desktop runtime 계약만 사용해 단일 synthetic root 통합 테스트를 먼저 작성하고, 성공/실패 및 재시작 readback을 확인한다.
마지막 검증: `cargo test -p cabinet-usecases -p cabinet-adapters --locked --offline` PASS; 관련 8 native targets PASS (56/56)
문서 동기화: task001 완료; 새 test index 판정은 task002에서 수행
차단 요인: 없음
