# 데이터 수명주기 정책

목적: REQ-04~08/13/14에 공통인 보존·삭제·복원 정책을 한 곳에서 소유한다. 기존 승인 D1 유지. [결정 기록](../decisions/product-direction.md), [문서 계약](../domains/documents/contract.md), [첨부 계약](../domains/assets/contract.md)을 함께 읽는다.

## 원본과 참조의 기준

| ID | 확정 정책 |
| --- | --- |
| DATA-01 | 문서 canonical은 Markdown source. current와 immutable version history는 별개이며 current 조회를 history 전체 스캔으로 구현하지 않는다 |
| DATA-02 | asset 원본 bytes·metadata·문서 association은 별개. asset은 stable identity로 참조하며 사용자 원본 절대 경로에 의존하지 않는다 |
| DATA-03 / D1 | 원본 삭제 판단은 **current Document와 보관된 항목을 포함한 current Canvas**의 실제 참조다. history·stale projection·UI 선택/현재 페이지 일부로 판단하지 않는다 |
| DATA-04 / D1 | 위 두 current 참조 수가 모두 0일 때만 원본 삭제 가능. 연결 해제는 원본 삭제가 아니며 다른 문서/Canvas 참조를 보존한다 |
| DATA-05 / D1 | current 문서 삭제와 asset 원본 삭제 모두 과거 version history와 이미 생성된 backup/export를 함께 지우지 않는다 |
| DATA-06 / D1 | 원본이 없어진 과거 snapshot 복원은 BlockedMissingAssets로 **write 없이** 차단한다. 새 backup은 삭제한 원본 bytes를 포함하지 않으며 history의 identity는 보존한다 |
| DATA-07 | 복원은 preview 당시 expected current version을 guard하고 새 version append 뒤 current를 전환한다. 과거 snapshot을 덮어쓰지 않는다 |
| DATA-08 | 완료는 durable readback과 해당 projection/association의 일치 뒤에만 확정. 부분 실패는 RecoveryRequired 등 typed 결과로 표시하며 성공으로 숨기지 않는다 |
| DATA-09 | mutation은 root-scoped writer guard와 operation identity로 직렬화·복구한다. 같은 요청 재시도에서 version/association/journal 결과를 중복 생성하지 않는다 |
| DATA-10 | current projection이 없으면 남은 pointer/history만으로 현재 문서 또는 전역 Graph node를 부활시키지 않는다 |

## 판정과 실패 처리

| 작업·전제 | 허용 결과 | 거부·부분 실패 때 보존 |
| --- | --- | --- |
| asset 연결 해제 | 해당 문서 association 변경 | 원본·metadata·다른 current 참조·history 보존 |
| 원본 삭제: current Document 또는 Canvas 참조 있음 | 차단, 현재 참조 안내 | 원본/metadata/검색 상태에 mutation 없음 |
| 원본 삭제: 두 current 참조 0, 정확한 preview/operation | 같은 guard 안에서 재확인 후 삭제·검색 projection 정리 | 중단 journal 유지, 같은 operation으로 재개. 완료로 표시하지 않음 |
| 복원: preview 이후 current 변경 | Conflict | append/current/association 모두 write 없음 |
| 복원: 필요한 원본 누락 | BlockedMissingAssets | current/history 불변. 임의 빈 첨부로 성공시키지 않음 |
| 복원: version append 뒤 current 전환 실패 | RecoveryRequired | 복원 전 current 보존, attempt를 성공 history로 표시하지 않음 |
| current 문서 삭제: expected version 불일치 | Conflict | 문서·선택·history·공유 원본 보존 |
| current 문서 삭제: projection 제거 뒤 fan-out/pointer 실패 | RecoveryRequired | history 보존, current 재노출 금지, 같은 expected 요청으로 잔여 단계 완료 |
| backup/restore 검증 실패 | typed 오류/복구 필요 | 이전 정상 데이터와 원본 backup 보존. 검증 전 교체 성공 주장 금지 |

참조 수와 preview는 최종 mutation의 권한이 아니다. 실행 시 같은 workspace guard 안에서 current authority를 재확인한다. 삭제 전 확인 화면과 저장소 경계의 검증을 서로 대체하지 않는다.

## 복구·증거·보안

기존 journal·checksum·claim과 보존 규칙을 사용하며 새 저장 형식이나 Git migration을 도입하지 않는다. 작업 중 프로세스가 중단되면 마지막 durable 상태와 operation을 기준으로 재개한다. 모든 장애를 자동 복구할 수 있다고 가정하지 않는다. 복구 불가능/손상은 안정적인 error code와 다음 행동으로 드러낸다.

백업 보존 기간·자동 원본 영구 보관·RPO/RTO를 새로 정하지 않았다. 사용자 원본, 실제 개인 workspace와 기존 backup을 테스트 cleanup 대상으로 삼지 않는다. fault injection은 명시적으로 소유한 synthetic fixture에만 적용한다.

검증은 [CASE-MAC-005~008](../plans/macos-personal-readiness.md)의 내용·version·association·참조 수·storage readback으로 판정한다. 로그나 증거에 문서 원문·파일 bytes·원본 파일명·절대 경로·secret을 싣지 않는다. synthetic digest와 마스킹된 안정 식별자를 사용한다.
