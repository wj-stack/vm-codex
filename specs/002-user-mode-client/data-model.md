# Data Model: User-Mode Driver Communication Interface

**Feature**: 002-user-mode-client  
**Date**: 2026-04-17

## Entities

### 1) ClientConfig

- **Purpose**: 描述客户端运行配置与连接参数。
- **Fields**:
  - `device_path` (string): 驱动设备路径。
  - `request_timeout_ms` (u32): 单次请求超时。
  - `default_target` (optional TargetSelector): 默认目标进程。
  - `verbose_logging` (bool): 是否输出调试日志。
- **Validation**:
  - `request_timeout_ms` 必须在安全范围（例如 100ms - 30000ms）。
  - `device_path` 不能为空。

### 2) TargetSelector

- **Purpose**: 目标进程选择信息。
- **Fields**:
  - `pid` (optional u32)
  - `process_name` (optional string)
- **Validation**:
  - `pid` 与 `process_name` 至少一个存在。
  - 当二者同时存在时，以 `pid` 优先。

### 3) MemoryOperationRequest

- **Purpose**: 统一的读写请求模型。
- **Fields**:
  - `request_id` (u64): 客户端请求序列号。
  - `operation` (enum): `read | write`。
  - `target` (TargetSelector)
  - `address` (u64)
  - `size` (u32)
  - `payload` (optional bytes): 写入时必填。
  - `restore_after_write` (bool): 是否保存并恢复原始数据。
- **Validation**:
  - `size > 0`。
  - `write` 时 `payload` 长度必须与 `size` 一致。
  - 地址范围必须可表示且不溢出。

### 4) MemoryOperationResult

- **Purpose**: 读写操作结果。
- **Fields**:
  - `request_id` (u64)
  - `success` (bool)
  - `bytes_transferred` (u32)
  - `data` (optional bytes): 读操作返回。
  - `original_data` (optional bytes): 写入前快照（可选）。
  - `error` (optional ClientError)
  - `latency_ms` (u32)
- **Validation**:
  - `success=true` 时 `error` 必须为空。
  - `success=false` 时 `error` 必须存在。

### 5) DriverStatusSnapshot

- **Purpose**: 对驱动健康和运行态的用户态快照。
- **Fields**:
  - `driver_loaded` (bool)
  - `driver_version` (string)
  - `active_hooks` (u32)
  - `active_targets` (u32)
  - `last_error_code` (optional u32)
  - `uptime_seconds` (u64)
- **Validation**:
  - `driver_loaded=false` 时大部分运行时指标可以置零。

### 6) ClientError

- **Purpose**: 可操作的错误表示。
- **Fields**:
  - `code` (enum): `DriverNotLoaded | AccessDenied | InvalidTarget | InvalidAddress | Timeout | DeviceIoError | Internal`。
  - `message` (string): 面向用户的可读提示。
  - `suggestion` (string): 下一步建议（例如“请先加载驱动”）。
  - `raw_status` (optional i32): 底层错误码。

## Relationships

- `ClientConfig` 影响 `MemoryOperationRequest` 的默认行为和超时。
- 一个 `TargetSelector` 可关联多个 `MemoryOperationRequest`。
- 每个 `MemoryOperationRequest` 对应一个 `MemoryOperationResult`。
- `DriverStatusSnapshot` 可独立查询，也可附加到 `MemoryOperationResult` 供诊断。

## State Transitions

1. **Disconnected** -> **Connected**（成功打开设备）
2. **Connected** -> **TargetSelected**（设置目标进程）
3. **TargetSelected** -> **Operating**（read/write 请求中）
4. **Operating** -> **Connected**（请求完成）
5. 任意状态 -> **Error**（通信失败/权限问题）
6. **Error** -> **Connected/Disconnected**（恢复成功或退出）

## Notes

该模型直接覆盖 spec 中的三类关键实体（Target Process、Memory Operation、Driver Status），并为任务阶段的 API 设计、CLI 参数映射与测试用例提供统一语义。
