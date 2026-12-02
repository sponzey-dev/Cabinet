# 작업 079: Maintained HTTP Runtime Dependency Gate
Status: Completed

## 목표와 범위

- [x] personal-local listener의 HTTP runtime을 hand-rolled parser 없이 유지보수되는 cached dependency로 확정한다.
- [x] 선택한 dependency의 direct manifest, offline lock, license와 package footprint 기준을 다음 listener task에 전달한다.
- 제외: socket/listener 구현, route handler, UI, package release claim.

## 방법 선택

- 현재 순간: `cabinet-server`는 direct HTTP runtime dependency가 없고 lock에는 Hyper/Tokio 계열이 이미 존재한다.
- 대상 언어·실행 단위: Rust Cargo manifest와 cached crate metadata.
- 지배적 위험: 직접 parser를 만들거나 lock/license/package 영향을 확인하지 않은 runtime을 추가하는 것.
- 선택한 방법론·패턴: dependency gate; cached Hyper 1.10.1, hyper-util 0.1.20, Tokio 1.52.3의 direct-use 적합성을 검증한다.
- 검증 근거·종료 기준: license metadata, `--locked --offline` cargo check와 direct manifest contract가 같은 versions/features를 가리킨다.

## 검증

- [x] RED: `cabinet-server` manifest에 HTTP runtime direct dependency가 없음을 확인했다.
- [x] GREEN: Hyper 1.10.1, hyper-util 0.1.20, Tokio 1.52.3과 body dependencies의 direct manifest 및 locked/offline check를 통과시켰다.
- [x] REFACTOR: HTTP/1 server, Tokio bridge/runtime과 bounded body에 필요한 features만 선택했다.
- [x] DOCS: README Rust dependency/license table을 동기화했다.
- [x] REVIEW: lock/cache는 MIT 계열이며 새 dependency는 server adapter에만 선언되고 server process/config/Node.js 요구를 추가하지 않는다.

## 결과

- 변경: `cabinet-server` direct runtime dependencies와 lock entry.
- 테스트: `cargo check -p cabinet-server --locked --offline` -> PASS.
- 문서: `README.md` Rust dependency/license table updated.
- 위험/다음: Hyper runtime은 다음 listener adapter task에서만 socket I/O를 소유한다.
