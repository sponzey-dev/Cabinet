# Task 057. 잔존 문서 6개 완전 삭제 및 projection 재생성

## 1. Task Purpose

- [x] 사용자 문서 목록에 없는 오래된 문서 6개를 명시적 승인에 따라 완전히 삭제한다.
- [x] 유지 대상 `두번째 문서`와 그 첨부 연결을 보존한다.
- [x] 검색, 링크, Graph가 삭제 후 남은 문서 1개만 반영하게 한다.

## 2. Current Context

- [x] Task 056은 저수준 current 저장소의 7개 레코드를 모두 활성 문서로 잘못 간주했다.
- [x] 사용자-facing Home projection에는 `두번째 문서`만 존재했다.
- [x] 제거 대상은 오래된 문서 본문, 이력, pointer, projection과 projection work에만 참조됐고 Canvas 및 asset association에는 참조되지 않았다.

## 3. Scope

### Included

- [x] 제거 대상 6개의 current body, path index, legacy/authoritative pointer와 version history를 삭제한다.
- [x] 파생 search/link/Graph projection과 projection work를 비우고 남은 current 문서로 재생성한다.
- [x] 실제 프로필 재시작, 전체 참조 스캔과 native Home screenshot을 검증한다.

### Excluded

- [x] 유지 문서의 본문, 버전, attachment association과 asset object를 변경하지 않는다.
- [x] 서버, SaaS, 협업 또는 deferred platform 범위를 추가하지 않는다.

## 4. Architecture and Safety

- [x] 삭제는 사용자의 `완전 삭제` 명시 승인 이후에만 실행했다.
- [x] 공유 asset 생명주기와 document association을 사전 검사했고 제거 대상 association이 없음을 확인했다.
- [x] 체크섬이 있는 파생 파일을 수동 편집하지 않고 전체 파생 projection을 제거한 뒤 기존 startup reconciliation으로 재생성했다.
- [x] 앱 프로세스를 삭제 전에 종료해 동시 write를 차단했다.

## 5. Validation

- [x] current document directory, path index, legacy pointer, authoritative pointer, legacy history와 authoritative history가 각각 1개다.
- [x] 재시작 후 search record, link projection과 Graph projection이 각각 1개다.
- [x] 삭제한 6개 문서의 평문 및 hex-encoded identity 참조는 앱 데이터 전체에서 0개다.
- [x] attachment association 1개가 유지됐다.
- [x] native Home은 `두번째 문서`와 `1개 항목 · 0개 연결`만 표시한다.
- [x] 새 앱 프로세스가 정상 실행 상태다.

## 6. Completion Report

- [x] 삭제 대상 문서 6개의 원본, 이력, pointer와 파생 projection을 완전 삭제했다.
- [x] 남은 문서 1개를 기준으로 startup reconciliation이 search/link/Graph를 재생성했다.
- [x] 내부 식별자, 파일 경로 또는 삭제 문서 제목을 사용자 UI와 로그에 노출하지 않았다.
- [x] 추가 task가 필요한 잔여 데이터 불일치는 발견되지 않았다.
