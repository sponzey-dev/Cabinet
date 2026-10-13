# 작업 056: Shared V2 Public Resource URI Codec Tidy First
Status: Completed

## 목표와 범위
- [x] v2 public resource URI encode/parse/decode contract를 adapter에서 composition-neutral core로 이동하고 adapter compatibility re-export를 남긴다.
- [x] current URI tests and MCP output mapper regression이 동작 변경 없이 통과함을 확인한다.

## 검증
- [x] GREEN: core URI contract (2), adapter compatibility (2), MCP output mapper (5) pass.
- [x] REFACTOR: no behavior change, no storage/listener dependency.
- [x] DOCS: core and adapter source indexes updated.
- [x] REVIEW: no duplicate codec implementation remains.
