---
description: "Task list for user-mode driver communication interface"
---

# Tasks: User-Mode Driver Communication Interface

**Input**: Design documents from `/specs/002-user-mode-client/`
**Prerequisites**: `plan.md` (required), `spec.md` (required), `research.md`, `data-model.md`, `contracts/`

**Tests**: 规范未显式要求 TDD 先行；本任务清单以实现为主，并在收尾阶段加入集成验证任务。

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: 可并行执行（不同文件且无未完成依赖）
- **[Story]**: 所属用户故事（`[US1]`, `[US2]`, `[US3]`）
- 每条任务都包含明确文件路径

## Path Conventions

- 内核驱动代码保持在 `src/`
- 新增用户态代码在 `client/`
- 公共测试在 `tests/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: 初始化用户态客户端工程结构与基础依赖。

- [x] T001 Create client workspace structure in `client/vt-codex-client/` and `client/vt-codex-cli/`
- [x] T002 Initialize library crate manifest in `client/vt-codex-client/Cargo.toml`
- [x] T003 [P] Initialize CLI crate manifest in `client/vt-codex-cli/Cargo.toml`
- [x] T004 [P] Add workspace members for client crates in root `Cargo.toml`
- [x] T005 Create client library entrypoint and module declarations in `client/vt-codex-client/src/lib.rs`
- [x] T006 [P] Create CLI entrypoint and command routing skeleton in `client/vt-codex-cli/src/main.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: 完成所有用户故事共享的通信、模型、错误与契约基础层。

**⚠️ CRITICAL**: 本阶段完成前不得开始任何用户故事实现。

- [x] T007 Implement driver connection/session abstraction in `client/vt-codex-client/src/connection.rs`
- [x] T008 [P] Define shared request/response entities from data model in `client/vt-codex-client/src/models.rs`
- [x] T009 [P] Implement standardized error model and suggestion mapping in `client/vt-codex-client/src/error.rs`
- [x] T010 Implement IOCTL contract constants and payload codec in `client/vt-codex-client/src/protocol.rs`
- [x] T011 Implement operation dispatcher with request ID and timeout handling in `client/vt-codex-client/src/operations.rs`
- [x] T012 Implement driver status query interface in `client/vt-codex-client/src/status.rs`
- [x] T013 [P] Implement CLI output formatter for success/error/status rendering in `client/vt-codex-cli/src/output.rs`
- [x] T014 Wire library API exports for CLI consumption in `client/vt-codex-client/src/lib.rs`

**Checkpoint**: Foundation ready - all user stories can start.

---

## Phase 3: User Story 1 - Simple Memory Read Operations (Priority: P1) 🎯 MVP

**Goal**: 通过用户态 CLI/库快速读取目标进程内存，并提供可读错误反馈。

**Independent Test**: 运行 `vt-codex read --pid <pid> --address <addr> --size <n>` 可读取数据；无效 PID/地址返回可读错误。

### Implementation for User Story 1

- [ ] T015 [US1] Implement target selection API by PID/name in `client/vt-codex-client/src/target.rs`
- [ ] T016 [US1] Implement read-memory high-level API in `client/vt-codex-client/src/operations.rs`
- [ ] T017 [P] [US1] Implement `target` CLI command in `client/vt-codex-cli/src/commands/target.rs`
- [ ] T018 [P] [US1] Implement `read` CLI command in `client/vt-codex-cli/src/commands/read.rs`
- [ ] T019 [US1] Integrate read command with output formatter and error mapping in `client/vt-codex-cli/src/main.rs`
- [ ] T020 [US1] Add invalid target/address handling flow in `client/vt-codex-client/src/error.rs`

**Checkpoint**: US1 可独立演示并满足 MVP。

---

## Phase 4: User Story 2 - Memory Write and Modification (Priority: P2)

**Goal**: 支持用户态写入目标进程内存，并可选恢复原始值。

**Independent Test**: 运行 `vt-codex write --pid <pid> --address <addr> --data <hex>` 后目标值改变，`--restore` 可恢复。

### Implementation for User Story 2

- [ ] T021 [US2] Implement write-memory API with payload validation in `client/vt-codex-client/src/operations.rs`
- [ ] T022 [P] [US2] Implement original-bytes snapshot and restore workflow in `client/vt-codex-client/src/operations.rs`
- [ ] T023 [P] [US2] Implement `write` CLI command with restore flag in `client/vt-codex-cli/src/commands/write.rs`
- [ ] T024 [US2] Integrate write command result reporting in `client/vt-codex-cli/src/main.rs`
- [ ] T025 [US2] Add write permission and payload mismatch error mapping in `client/vt-codex-client/src/error.rs`

**Checkpoint**: US2 可独立执行，且不影响 US1。

---

## Phase 5: User Story 3 - Driver Status and Advanced Control (Priority: P3)

**Goal**: 支持状态查询、多目标切换与复杂错误恢复建议。

**Independent Test**: 运行 `vt-codex status` 可显示驱动状态；切换目标和异常场景均给出可操作反馈。

### Implementation for User Story 3

- [ ] T026 [US3] Implement driver status aggregation API in `client/vt-codex-client/src/status.rs`
- [ ] T027 [P] [US3] Implement `status` CLI command in `client/vt-codex-cli/src/commands/status.rs`
- [ ] T028 [US3] Implement multi-target context management in `client/vt-codex-client/src/target.rs`
- [ ] T029 [US3] Add lifecycle handling for driver unavailable/unloaded states in `client/vt-codex-client/src/connection.rs`
- [ ] T030 [US3] Integrate advanced recovery suggestions in CLI outputs in `client/vt-codex-cli/src/output.rs`

**Checkpoint**: US1+US2+US3 全部可独立运行。

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: 完整性、稳定性与交付质量收尾。

- [ ] T031 [P] Add unit tests for model validation and error mapping in `client/vt-codex-client/tests/model_error_tests.rs`
- [ ] T032 Add integration scenario for read/write/status happy path in `tests/integration/test_client_driver_flow.rs`
- [ ] T033 [P] Add integration scenarios for failure cases (driver missing, invalid PID, timeout) in `tests/integration/test_client_failures.rs`
- [ ] T034 Run quickstart command validation and update examples in `specs/002-user-mode-client/quickstart.md`
- [ ] T035 [P] Add CLI help and usage consistency checks in `client/vt-codex-cli/tests/help_output_tests.rs`
- [ ] T036 Run quality gates and fix issues from `cargo test && cargo clippy` across `client/vt-codex-client/` and `client/vt-codex-cli/`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: 无依赖，可立即开始
- **Phase 2 (Foundational)**: 依赖 Phase 1，阻塞所有用户故事
- **Phase 3/4/5 (User Stories)**: 均依赖 Phase 2 完成
- **Phase 6 (Polish)**: 依赖目标用户故事完成

### User Story Dependencies

- **US1 (P1)**: Foundational 完成后可独立开始，作为 MVP
- **US2 (P2)**: 依赖 Foundational，可复用 US1 的 target 与输出能力
- **US3 (P3)**: 依赖 Foundational，可并行于 US2 推进

### Parallel Opportunities

- Phase 1: T003, T004, T006 可并行
- Phase 2: T008, T009, T013 可并行
- US1: T017 与 T018 可并行
- US2: T022 与 T023 可并行
- US3: T027 可与 T028 并行
- Polish: T031, T033, T035 可并行

---

## Parallel Example: User Story 1

```bash
Task: "Implement target CLI command in client/vt-codex-cli/src/commands/target.rs"   # T017
Task: "Implement read CLI command in client/vt-codex-cli/src/commands/read.rs"       # T018
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. 完成 Phase 1 + Phase 2  
2. 完成 US1（T015-T020）  
3. 验证读取路径和错误提示可用  

### Incremental Delivery

1. 交付 US1（可读）  
2. 增量交付 US2（可写+可恢复）  
3. 增量交付 US3（状态与高级控制）  
4. 最后执行 Phase 6 统一质量收尾  

### Parallel Team Strategy

1. 团队先完成 Setup + Foundational  
2. 开发 A 负责 US1，开发 B 负责 US2，开发 C 负责 US3  
3. 在 Polish 阶段汇总测试与文档  

---

## Notes

- 全部任务均符合严格格式：`- [ ] Txxx [P?] [USx?] 描述 + 文件路径`
- 用户故事阶段任务均带 `[USx]` 标签
- Setup/Foundational/Polish 阶段任务不带故事标签
- 每个故事都可独立验证，不依赖后续故事完成
