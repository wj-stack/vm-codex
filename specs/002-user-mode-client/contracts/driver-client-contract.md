# Driver-Client Contract (User-Mode Interface)

**Feature**: 002-user-mode-client  
**Type**: Interface Contract (Client <-> Driver)

## Goals

- 提供稳定、可版本化的用户态调用契约。
- 抽象底层驱动实现细节，保持客户端接口可用性。

## Contract Surface

### 1) Initialize Session

- **Input**: `ClientConfig`
- **Output**: `SessionHandle` + `DriverStatusSnapshot`
- **Failure Modes**: Driver not loaded, permission denied, incompatible version.

### 2) Set Target

- **Input**: `TargetSelector`
- **Output**: `OperationResult` (success/failure)
- **Guarantees**: 后续 read/write 默认作用于该目标。

### 3) Read Memory

- **Input**: `MemoryOperationRequest { operation=read }`
- **Output**: `MemoryOperationResult { data }`
- **Validation**: 地址和长度必须有效；目标进程必须存在。

### 4) Write Memory

- **Input**: `MemoryOperationRequest { operation=write, payload }`
- **Output**: `MemoryOperationResult`
- **Validation**: payload 长度与 size 一致；支持可选 restore。

### 5) Query Status

- **Input**: optional `scope`（global / target-specific）
- **Output**: `DriverStatusSnapshot`

### 6) Close Session

- **Input**: `SessionHandle`
- **Output**: acknowledgement

## Versioning Rules

- 使用 `major.minor` 协议版本。
- `major` 变化表示不兼容变更。
- 客户端启动时必须检查驱动协议版本并给出清晰提示。

## Error Contract

所有失败返回标准化错误对象：

- `code`
- `message`
- `suggestion`
- `raw_status` (optional)

## Non-Functional Expectations

- 默认请求超时可配置。
- 支持并发会话。
- 不应泄露敏感内核内部细节给用户态。
