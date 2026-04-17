# Implementation Plan: User-Mode Driver Communication Interface

**Branch**: `002-user-mode-client` | **Date**: 2026-04-17 | **Spec**: [specs/002-user-mode-client/spec.md](spec.md)  
**Input**: Feature specification from `/specs/002-user-mode-client/spec.md`

## Summary

本特性面向安全研究人员，目标是提供一个稳定、易用的用户态交互层，使其能够在不关心底层驱动细节的情况下完成目标进程内存读写与运行状态查询。该能力将以“可复用库 + 便捷 CLI”交付，覆盖读取（P1）、写入（P2）和状态管理（P3）三条用户故事主线。

## Technical Context

**Language/Version**: Rust (stable, user-mode)  
**Primary Dependencies**: `windows` (Win32 bindings), `clap` (CLI), `thiserror`/`anyhow` (error model), existing driver contract types  
**Storage**: N/A  
**Testing**: `cargo test && cargo clippy` + integration scenarios with loaded driver  
**Target Platform**: Windows 10/11 x64 user-mode environment  
**Project Type**: Client library + CLI tool  
**Performance Goals**: Typical read/write request completes within user-perceived interactive latency (sub-second); supports 100 consecutive operations without session loss  
**Constraints**: Must preserve stealth workflow, provide actionable errors, gracefully handle driver unavailable/target termination cases  
**Scale/Scope**: Single operator usage as primary; support multiple concurrent client instances

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

**Status: PASSED**

- Constitution file is placeholder-only, so no enforceable explicit gate text exists.
- Workspace active rules require Rust-oriented workflow; this plan remains Rust-first.
- Design is additive and does not conflict with existing kernel driver structure.
- Complexity is justified by usability and reliability requirements in spec.

**Post-Design Re-check: PASSED**

- Contract, data model, and quickstart align with the spec and preserve clear scope boundaries.
- No unresolved clarifications remain.

## Project Structure

### Documentation (this feature)

```text
specs/002-user-mode-client/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── driver-client-contract.md
└── tasks.md
```

### Source Code (repository root)

```text
src/                         # Existing kernel driver
client/
├── vt-codex-client/
│   ├── src/
│   │   ├── lib.rs
│   │   ├── connection.rs
│   │   ├── operations.rs
│   │   ├── status.rs
│   │   └── error.rs
│   └── tests/
└── vt-codex-cli/
    ├── src/
    │   ├── main.rs
    │   ├── commands/
    │   │   ├── read.rs
    │   │   ├── write.rs
    │   │   ├── target.rs
    │   │   └── status.rs
    │   └── output.rs
    └── tests/

tests/
├── integration/
└── unit/
```

**Structure Decision**: 使用双模块结构（库 + CLI），以便同时满足脚本化调用与命令行快速操作场景；与现有驱动代码解耦，降低跨层改动风险。

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|--------------------------------------|
| Introduce client library and CLI | Needed to satisfy ease-of-use and automation goals | CLI-only or library-only cannot serve all researcher workflows |
| Explicit driver-client contract | Needed for versioning and compatibility | Ad-hoc parameter passing is fragile and hard to test |

## Phase 0: Research Output

见 `research.md`，已完成以下结论：
- 采用 DeviceIoControl + IOCTL 契约作为通信基线。
- 采用统一请求/响应与错误模型。
- 先交付读/写核心路径，再补充状态管理与多目标能力。

## Phase 1: Design Output

- `data-model.md`: 定义 ClientConfig、TargetSelector、MemoryOperationRequest/Result、DriverStatusSnapshot、ClientError。
- `contracts/driver-client-contract.md`: 定义会话、目标设置、读写、状态查询、关闭会话等接口契约与版本规则。
- `quickstart.md`: 给出前置条件、CLI 使用示例、故障排查与验证步骤。

## Implementation Readiness

本计划已满足进入 `/speckit.tasks` 的条件：
- 需求可追踪到用户故事；
- 契约与数据模型齐备；
- 无 `NEEDS CLARIFICATION` 项；
- 技术路径和结构决策明确。
