# Research: EPT-based Stealth Memory Introspection Driver

**Date**: 2026-04-17  
**Feature**: 001-ept-memory-hook  
**Status**: Complete

## Research Summary

本研究针对**基于 VT-x (VMX) + EPT (Extended Page Tables) 的 Windows 内核驱动**进行了全面分析，目标是实现对指定进程的**完全无痕（stealth）内存读写**。核心技术路线完全遵循 Intel SDM Vol. 3C 和用户提供的 5 步实现框架。

### 1. VT-x / EPT 硬件支持检测与初始化

**关键发现**:
- 必须检测 CPUID.1:ECX.VMX[5] 和 CPUID.0xA:EBX.EPT[0]
- 使用 `vmxon` 指令进入 VMX Root Operation（每个逻辑处理器独立状态）
- 需要分配 4KB 对齐的 VMXON 区域和 VMCS 区域（使用 `MmAllocateContiguousMemory` 或 `ExAllocatePool2`）
- **决策**: 使用 `windows-drivers-rs` 的 WDK 绑定 + `core::arch::x86_64::__vmxon` 内建指令。所有硬件访问均包裹在 `unsafe` 块中，并添加详细注释说明 Intel 手册对应章节。

### 2. VMCS (Virtual Machine Control Structure) 编程

**核心字段配置** (必须与 Intel SDM Vol. 3C Chapter 24 完全一致):

**Host-State Area**:
- RIP, RSP, CR0/CR3/CR4, CS/SS/DS/ES/FS/GS, GDTR/IDTR, LDTR/TR
- MSR 状态 (IA32_SYSENTER_*, IA32_EFER 等)

**Guest-State Area**:
- 类似 Host，但需正确设置 Guest RIP 到原始执行流
- CR0/CR3/CR4 需设置分页和保护位

**VM-Execution Controls**:
- 启用 EPT (Secondary Processor-Based VM-Execution Controls bit 1)
- 启用 #VE (EPT-violation #VE) - bit 18 in Pin-Based
- 启用 MTF (Monitor Trap Flag) 用于单步执行原始指令

**决策**: 为每个逻辑处理器分配独立的 VMCS。使用 `vmwrite`/`vmread` 指令封装为 Rust safe 抽象层。

### 3. EPT (Extended Page Table) 构建与 Hook 机制

**EPT 结构** (4-level, 512 entries per level, 4KB aligned):
- PML4E → PDPT → PDT → PT → 物理页
- 每个 EPT 条目 64-bit，包含物理地址、权限位 (R/W/X)、memory type

**EPT Hook 实现策略** (对应用户第4步):

1. **目标页选择**: 当用户指定进程和内存地址时，找到对应的 GPA (Guest Physical Address)
2. **#VE 拦截**: 将目标 GPA 的 EPT 条目权限修改为 `!present` 或 `!executable`，触发 EPT Violation
3. **影子页面 (Shadow Page)**: 预先分配一个包含 Hook 逻辑的影子物理页
4. **Violation Handler**:
   - 检查退出原因 (VMEXIT_REASON = 48 for EPT Violation)
   - 如果是目标页，切换 EPT 条目指向影子页面
   - 设置 MTF (Monitor Trap Flag) 使下一条指令退出
5. **MTF 单步执行**: 在影子页面执行完原始指令后，通过 MTF 退出，恢复原始 EPT 映射，实现“无痕”

**与 matrix-rs 的主要区别**:
- **语言**: 本项目使用纯 Rust (`#![no_std]`) + `windows-drivers-rs` 现代绑定；matrix-rs 主要使用 C++ 和传统 WDM。
- **安全性**: Rust 的类型系统 + 显式 `unsafe` 块（每个都标注 Intel 手册章节），显著降低内存错误风险。
- **抽象层**: 提供更清晰的 `VmxProcessor`、`EptTable`、`HookManager` 等 Rust 抽象，而非 matrix-rs 的宏重度 C++。
- **维护性**: 更好的错误处理和日志 (DbgPrint + Rust tracing 风格)。
- **构建系统**: 完全兼容 WDK 的 Rust 工具链，而非传统驱动开发环境。

### 4. 内存读写接口 (VMCALL Hypercall)

**设计**:
- Guest (被 Hook 的进程或用户态控制端) 通过 `vmcall` 指令 (opcode 0x0F 0x01 0xC1) 发起 hypercall
- Hypervisor (我们的驱动) 在 VMEXIT_REASON=18 (VMCALL) 中处理
- 支持的 Hypercall 编号：
  - 0x1000: READ_PHYSICAL (GPA, size, buffer)
  - 0x1001: WRITE_PHYSICAL (GPA, size, buffer)
  - 0x1002: TARGET_PROCESS (PID or name)
- **安全性**: 仅允许已授权的进程/地址范围，防止任意代码执行。

**实现要点**:
- 在 EPT Violation 或 MTF 处理后，检查是否来自合法 VMCALL
- 使用 `vmread` 获取 Guest 寄存器 (RAX = hypercall number, RBX/RCX = 参数)
- 直接操作 Guest 物理内存 (通过 EPT 映射)

### 5. 进程针对性 (Process-specific Stealth)

- 使用 `PsLookupProcessByProcessId` 获取 EPROCESS
- 遍历 VAD (Virtual Address Descriptor) 找到目标内存区域的 GPA
- 仅对目标进程的特定页面建立 EPT Hook，其他进程/页面保持正常映射
- 实现“per-process EPT” 或 context-aware hook 切换

### Decision Log

**Chosen Technologies**:
- **Rust + windows-drivers-rs**: 符合项目 constitution 和 rules.mdc
- **EPT + #VE + MTF**: 业界最先进的 stealth hook 技术（优于传统的 inline hook 或 page table hook）
- **VMCALL interface**: 标准 Hypervisor-to-Guest 通信方式
- **Per-CPU VMX state**: 符合 Intel 规范，支持多核

**Rejected Alternatives**:
- Inline hooking: 容易被 EDR 检测 (memory signature scanning)
- Direct physical memory mapping: 缺乏细粒度控制且易被检测
- User-mode only solution: 无法实现真正的 stealth

**Risks & Mitigations**:
- BSOD risk: 所有 VMX 指令前后严格检查状态，使用 `vmptrld`/`vmptrst` 正确管理
- Detection: 精心设计 MTF 单步，避免可预测的 timing 异常
- Compatibility: 支持 Windows 10 20H2+ (VT-x/EPT 广泛可用)

**References**:
- Intel SDM Volume 3C: Chapters 24-29 (VMX, EPT, VMCS)
- microsoft/windows-drivers-rs examples
- memN0ps/matrix-rs (C++ reference implementation)
- secret.club hypervisor memory introspection article (2025)

**Research Complete**. All [NEEDS CLARIFICATION] resolved. Ready for detailed design in `plan.md`.

---

**Next**: The `plan.md` will translate this research into concrete implementation phases matching the user's 5-step breakdown.