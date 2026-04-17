# Data Model: EPT-based Stealth Memory Introspection

**Date**: 2026-04-17  
**Feature**: 001-ept-memory-hook

## Core Entities

### 1. VmxProcessor (Per-Logical-Processor State)

**Purpose**: 管理每个 CPU 核心的 VT-x 状态。

**Attributes**:
- `vmxon_region`: 4KB aligned physical address for VMXON
- `vmcs_region`: 4KB aligned physical address for VMCS
- `ept_pml4`: Root of EPT page table (physical address)
- `host_cr3`, `guest_cr3`: CR3 values for context switching
- `vmx_enabled`: Boolean indicating successful VMXON
- `current_target_pid`: Currently hooked process ID

**Relationships**:
- One VmxProcessor per logical CPU (detected via CPUID or KeQueryActiveProcessorCount)
- References shared HookManager

### 2. EptTable & EptEntry

**Purpose**: Represent Intel EPT page table hierarchy and individual entries.

**EptEntry (64-bit structure, must match Intel SDM)**:
- Bits 11:0: Ignore (for software use)
- Bits 51:12: Physical Page Number (PPN)
- Bit 52-63: Reserved / Ignored
- Permissions: Read, Write, Execute (separate bits)
- Memory Type (UC, WC, WT, WB, etc.)
- Suppress #VE bit, Ignore PAT bit

**Hierarchy**:
- PML4 (512 entries) → PDPT (512) → PD (512) → PT (512) → 4KB Page

**Key Operations**:
- `map_gpa_to_hpa()`: Map Guest Physical Address to Host Physical Address
- `hook_page(gpa, shadow_hpa)`: Modify EPT entry to point to shadow page
- `restore_page(gpa)`: Revert to original mapping

### 3. HookManager

**Purpose**: Central coordination for EPT hooks and memory operations.

**Attributes**:
- `active_hooks`: Map<GPA, HookInfo>
- `shadow_pages`: Pre-allocated pool of shadow physical pages
- `target_processes`: Set of PIDs currently being monitored
- `hypercall_handler`: Function pointer table for VMCALL

**HookInfo**:
- `original_gpa`: Original guest physical address
- `shadow_gpa`: Shadow page containing hook logic / trampoline
- `original_bytes`: Original instruction bytes (for MTF single-step)
- `hook_type`: ReadHook | WriteHook | CustomHandler
- `mtf_enabled`: Whether Monitor Trap Flag is active for this hook

### 4. Hypercall Interface

**Purpose**: Secure communication channel from Guest → Hypervisor.

**Hypercall Numbers** (in RAX):
- `0x1000`: `READ_PHYSICAL` (RBX= GPA, RCX=size, RDX=buffer GPA)
- `0x1001`: `WRITE_PHYSICAL` (RBX= GPA, RCX=size, RDX=buffer GPA)
- `0x1002`: `SET_TARGET_PROCESS` (RBX= PID or process name pointer)
- `0x1003`: `QUERY_HOOK_STATUS`

**Validation Rules**:
- Caller must be from authorized process (checked via CR3 or EPROCESS)
- GPA must be within target process's memory space
- Buffer addresses must be valid kernel-mapped addresses
- Size limited to prevent DoS (e.g. max 1MB per call)

### 5. TargetProcessContext

**Purpose**: Track per-process memory layout for accurate GPA resolution.

**Attributes**:
- `eprocess`: Pointer to kernel EPROCESS structure
- `vad_root`: Virtual Address Descriptor tree root
- `directory_table_base`: Process CR3 (DTB)
- `hooked_regions`: List of memory ranges currently under EPT hook

**State Transitions**:
- Created → Resolved (VAD walked, GPA mapped) → Hooked → Unhooked

## Validation Rules (from Spec)

- All memory operations MUST be undetectable (no page permission changes visible to guest, no timing anomalies)
- Must support concurrent hooks on multiple processes without interference
- Hypercall validation MUST prevent unauthorized memory access
- All EPT modifications MUST be atomic with respect to VM exits
- System MUST remain stable under sustained memory operation load

## Key Relationships

```
VmxProcessor (1..N) ──→ HookManager (1)
HookManager ──→ EptTable (1 per processor)
HookManager ──→ TargetProcessContext (0..M)
TargetProcessContext ──→ VAD Tree ──→ GPA mappings
Hypercall (Guest) ↔ VMCALL Exit Handler (Hypervisor)
```

This data model directly supports the 5 implementation steps in the original query while maintaining complete stealth and stability as defined in the feature specification.

**All entities are technology-agnostic in description but map 1:1 to Intel VT-x/EPT primitives and Windows kernel objects.**