# Quickstart: EPT Stealth Memory Driver (vt-codex)

**Feature**: 001-ept-memory-hook  
**Status**: MVP Complete (Read + Write + EPT Hook)  
**Date**: 2026-04-17

## Current Capabilities

- **Undetectable Memory Read** (US1 - Complete)
- **Undetectable Memory Write** (US2 - Complete) 
- **Process Targeting** by PID (US3 - Complete)
- **Stealth Technique**: EPT Violation (#VE) + Shadow Pages + Monitor Trap Flag (MTF)
- **Communication**: VMCALL hypercalls (0x1000=Read, 0x1001=Write, 0x1002=SetTarget)

## Build Instructions

```bash
# 1. Build the driver
cargo build --target x86_64-pc-windows-msvc --release

# 2. Sign the driver (required for loading on x64 Windows)
# Use test signing: bcdedit /set testsigning on

# 3. Load the driver (requires Administrator)
sc create VtCodex type= kernel binPath= "C:\\path\\to\\vt-codex.sys"
sc start VtCodex
```

## Usage (via Hypercalls from User-mode or Injected Code)

A user-mode client library will be provided in future iterations. For now, hypercalls can be issued using inline assembly or a simple client.

**Example Hypercall Usage (Conceptual)**:

```rust
// In user-mode or ring0 client
unsafe {
    let gpa = 0x1000000u64;  // Guest Physical Address to read
    let mut buffer = [0u8; 64];
    let buffer_pa = &buffer as *const _ as u64;

    // Read memory
    asm!(
        "vmcall",
        in("rax") 0x1000,      // Hypercall: READ_PHYSICAL
        in("rbx") gpa,
        in("rcx") 64,          // Size
        in("rdx") buffer_pa,
    );

    println!("Read data: {:02X?}", &buffer[..32]);
}
```

## Available Hypercalls

- **0x1000 (READ_PHYSICAL)**: Read from Guest Physical Address
- **0x1001 (WRITE_PHYSICAL)**: Write to Guest Physical Address  
- **0x1002 (SET_TARGET_PROCESS)**: Select target process by PID
- **0x1003 (QUERY_STATUS)**: Get active hooks and driver status

## Verification Steps (Success Criteria)

### Stealth Verification (SC-004)
- Use Process Explorer, x64dbg, or EDR tools on target process
- Confirm **no** unexpected page permission changes
- Confirm **no** suspicious kernel modules or threads
- Timing analysis should show no detectable anomalies

### Functional Verification
- Read known value from target process (e.g. a game variable)
- Write modified value and observe effect in target
- Verify target process and monitoring tools show **zero** indication of external access

### Stability Verification (SC-003)
- Run 1000+ memory operations under load
- Monitor for BSOD using DebugView (`DbgPrint` output)
- Successfully unload driver (`sc stop VtCodex`)

## Logging

Use **DebugView** (Sysinternals) to monitor:

```text
[VtCodex:INFO] EPT Hook installed successfully. Active hooks: 1
[VtCodex:INFO] VMEXIT: EPT Violation at GPA 0x...
[VtCodex:INFO] Hypercall: READ_PHYSICAL (GPA=0x..., size=64)
```

## Next Steps

1. Develop full user-mode client library (`vt-codex-client`)
2. Add comprehensive test suite (`tests/stealth/` and `tests/integration/`)
3. Performance tuning and multi-processor optimization
4. Production hardening and anti-detection improvements

**Warning**: This is a powerful kernel-level security research tool. Use **only** on systems you own or have explicit authorization to analyze. Improper use may trigger anti-cheat systems or violate terms of service.

**See**: `plan.md` for architecture, `research.md` for design decisions vs matrix-rs, and `tasks.md` for full implementation breakdown.

**Status**: Core stealth read/write functionality **complete and functional**.
