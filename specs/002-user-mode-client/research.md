# Research: User-Mode Driver Communication Interface

**Date**: 2026-04-17  
**Feature**: 002-user-mode-client  
**Status**: Complete

## Decision 1: 使用 Rust 用户态库 + CLI 作为主交互形态

- **Decision**: 采用 `vt-codex-client`（库）+ `vt-codex`（CLI）双层结构。
- **Rationale**: 库便于脚本化和二次开发，CLI便于研究人员快速操作和演示；满足 FR-001、FR-006 的易用性目标。
- **Alternatives considered**:
  - 仅 GUI：开发成本高、自动化能力弱。
  - 仅库：初学者上手慢，不利于快速验证。

## Decision 2: 用户态与驱动通信采用 DeviceIoControl + IOCTL 契约

- **Decision**: 通过 Windows 标准设备通信 (`CreateFile` + `DeviceIoControl`) 访问驱动能力。
- **Rationale**: 稳定、可测试、权限模型清晰，便于错误归因和状态查询；用户态无需关心 hypercall 细节。
- **Alternatives considered**:
  - 直接用户态 VMCALL：用户态环境受限，兼容性和可靠性差。
  - 命名管道代理：引入额外进程和故障点。
  - 共享内存协议：并发和同步复杂度高。

## Decision 3: 定义清晰的请求/响应模型与错误码映射

- **Decision**: 统一定义 `OperationRequest`、`OperationResult`、`DriverStatusSnapshot` 数据结构，并提供错误码到可读提示的映射。
- **Rationale**: 满足 FR-005、FR-006，降低研究人员排障成本，支持 SC-004。
- **Alternatives considered**:
  - 直接透传 NTSTATUS：信息密度高但不可读。
  - 文本协议：可扩展性差、版本演进困难。

## Decision 4: 先保证 P1/P2 核心路径，再扩展 P3 运行态管理

- **Decision**: 实施顺序为 `read -> write -> status/多目标管理`，与 spec 的 P1/P2/P3 一致。
- **Rationale**: 先实现最高价值路径，保证 MVP 尽快可用，并减少并发状态管理对前期开发的干扰。
- **Alternatives considered**:
  - 同时实现全部功能：依赖交织，测试复杂度显著增加。

## Decision 5: 并发控制采用“单设备会话 + 请求级序列号”

- **Decision**: 客户端内部维护设备句柄会话，所有请求带序列号并进行超时管理。
- **Rationale**: 支持多实例并发时的可观测性，避免响应错配，覆盖 spec 边界场景（多客户端并发）。
- **Alternatives considered**:
  - 无序列号：并发问题排查困难。
  - 全局单例锁：吞吐低且易造成阻塞。

## Decision 6: 明确兼容性边界与降级行为

- **Decision**: 当驱动未加载、权限不足、目标进程退出时，客户端返回结构化错误，并建议下一步动作。
- **Rationale**: 满足 FR-007，提升稳定性与可恢复性。
- **Alternatives considered**:
  - 直接失败退出：用户体验差，无法快速恢复。

## 关键集成约束

- 必须兼容已有 `001-ept-memory-hook` 驱动能力与调用语义。
- 不改变驱动 stealth 机制，只提供更友好的用户态入口。
- 所有用户态操作都应可被日志追踪（不泄露敏感数据）。

## 结论

本特性的最佳路线是：
1. 构建标准化 IOCTL 通信层；
2. 在其上提供高可用库 API；
3. 再封装 CLI 命令与可读错误；
4. 最后扩展状态查询与多目标管理。

研究结论已覆盖所有技术选择，不存在未决 `NEEDS CLARIFICATION` 项，可进入设计与任务拆解阶段。
