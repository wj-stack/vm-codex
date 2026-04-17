# Quickstart: User-Mode Client for vt-codex Driver

**Feature**: 002-user-mode-client  
**Date**: 2026-04-17

## Prerequisites

1. 已完成并加载内核驱动（001-ept-memory-hook）。
2. 以管理员权限运行命令行。
3. Windows 环境可访问驱动设备路径。

## Build

```bash
# 进入仓库根目录
cargo build --release
```

## Basic Usage (CLI)

```bash
# 1) 选择目标进程
vt-codex target --pid 1234

# 2) 读取内存
vt-codex read --pid 1234 --address 0x7FF612340000 --size 64

# 3) 写入内存
vt-codex write --pid 1234 --address 0x7FF612340000 --data "90 90 90 90"

# 4) 查询状态
vt-codex status
```

## Library Usage (Conceptual)

```rust
let client = VtCodexClient::connect()?;
client.set_target_pid(1234)?;

let bytes = client.read_memory(0x7FF612340000, 64)?;
client.write_memory(0x7FF612340000, &[0x90, 0x90, 0x90, 0x90])?;

let status = client.query_status()?;
println!("active hooks: {}", status.active_hooks);
```

## Verification Checklist

- 读取请求在预期时间内返回。
- 无效 PID/地址返回可读错误提示。
- 驱动未加载时给出明确恢复建议。
- 连续 100 次操作不会导致客户端崩溃。

## Troubleshooting

- **Driver not loaded**: 先确认内核驱动服务状态。
- **Access denied**: 使用管理员权限运行客户端。
- **Target not found**: 检查 PID 是否仍存在。
- **Timeout**: 调高客户端超时并检查系统负载。

## Next Step

运行 `/speckit.tasks` 生成可执行任务拆解，然后执行 `/speckit.implement`。
