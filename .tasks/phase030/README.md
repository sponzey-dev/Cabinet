# phase030 — 완료된 첨부 수명주기 A1~A4 기록

보관일: 2026-11-03. 사용자 선택: “phase030에 보관 후 새 계획 (권장)”.

[이전 완료 계획](plan.md)은 2026-10-13 승인된 같은 Mac 자동 범위의 완료 기록이다. [최종 감사](task077.md)·[최종 receipt](task077-final-release-receipt.json)·[실제 삭제 재시도/재시작](task076.md)은 당시 source/app에 귀속한다. 현재 실행 계획은 [새 plan](../plan.md), 현재 프로젝트 기준은 [문서 지도](../../.docs/README.md)다.

## 보관 범위와 보존

- 보관 직전 .tasks 직계 파일 117개(plan/state/task001~077·receipt·로그 등)를 그대로 이동했다. 기존 phase001~029 디렉터리 29개는 원래 위치에 유지한다.
- 이 안내를 제외한 기존 기록의 bytes를 편집하지 않는다. 과거 “활성/현재/미완료/다음 단계/phase030 미생성”은 작성 당시 맥락이며 새 실행 지시가 아니다.
- 보관은 별도 원격 백업·commit 또는 새 제품 검증이 아니다. 사람 GUI/clean-machine/production Keychain·서명/공개 RC·host 안정성의 미실행 상태를 바꾸지 않는다.

## 원문 경로 읽는 법

보관 원문은 작성 당시 경로를 유지한다. Markdown의 sibling task/receipt 링크는 이 폴더 안에서 계속 연결된다. 옛 .tasks root를 기준으로 한 phaseNNN 링크나 인라인 경로는 다음과 같이 해석한다.

| 원문 표기 | 현재 위치 |
| --- | --- |
| task077.md 또는 .tasks/task077.md | [phase030/task077.md](task077.md) |
| .tasks/plan.md (완료 A1~A4 기록을 지칭할 때) | [phase030/plan.md](plan.md) |
| phase029/plan.md 또는 .tasks/phase029/plan.md | [기존 phase029/plan.md](../phase029/plan.md) |
| phase029/task001.md | [기존 phase029/task001.md](../phase029/task001.md) |
| phase001~028/... | 기존 .tasks/phase001~028/... 경로 유지 |
| 프로젝트 소스·scripts·/tmp 등 literal 경로 | 당시 프로젝트 루트/host 기준. 현존·최신 검증 여부를 추정하지 않음 |

현행 README·AGENTS·.docs의 완료 증거 링크는 phase030을 직접 가리킨다. 이전 모든 phase와 이 폴더의 원문은 수정하지 않고 보존한다.
