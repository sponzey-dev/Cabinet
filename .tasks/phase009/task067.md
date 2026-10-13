# 작업 067: P1 듀얼 라이선스 정책 정합화
Status: Completed

## 목표와 범위
- [x] 승인된 GPLv3 오픈소스/별도 서면 상용 듀얼 라이선스 정책을 root 배포 표기와 Cargo metadata에 일치시킨다.
- [x] 상용 권리를 저장소만으로 부여하지 않는 배포 고지와 P1 decision gate를 기록한다.
- 제외: 상용 계약서·가격·법률 자문 작성, candidate engine 선택.

## 방법 선택
- 현재 순간: root GPLv3 전문과 Cargo `UNLICENSED`가 충돌했고, 저작권자가 듀얼 라이선스를 승인했다.
- 대상 언어·실행 단위: root distribution metadata와 P1 plan/documentation.
- 지배적 위험: 저장소 고지를 상용 계약으로 오해하거나 GPL 배포 경로와 Cargo metadata가 다시 어긋나는 것.
- 선택한 방법론·패턴: 문서 계약 변경 전 metadata contradiction을 RED로 확인하고, GPL metadata와 limited commercial notice를 최소로 정렬한다.
- 검증 근거·종료 기준: Cargo metadata가 GPL-3.0-only이고 root docs가 GPL path와 separate-written-commercial path를 같은 의미로 설명한다.

## 검증
- [x] RED: `cargo metadata --no-deps --format-version 1`은 `UNLICENSED`를 보고했고 root `LICENSE`와 충돌했다.
- [x] GREEN: workspace packages report `GPL-3.0-only`; `COMMERCIAL-LICENSE.md` limits non-GPL rights to a separate written agreement.
- [x] REFACTOR: not applicable.
- [x] DOCS: README, plan and commercial notice synchronized.
- [x] REVIEW: no commercial terms or legal conclusion is inferred.

## 결과
- 변경: Cargo license metadata, GPL/commercial distribution notice and plan decision gate.
- 테스트: `cargo metadata --no-deps --format-version 1` -> `GPL-3.0-only`; targeted stale-policy scan and `git diff --check` -> PASS.
- 문서: `README.md`, `COMMERCIAL-LICENSE.md`, `.tasks/plan.md` synchronized.
- 위험/다음: candidate compatibility record and final scorecard remain next.
