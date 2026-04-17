# Quickstart: EPT Stealth Memory Driver

**Feature**: 001-ept-memory-hook  
**Date**: 2026-04-17

## Prerequisites

1. **Hardware**: CPU with VT-x and EPT support (most Intel Core i5/i7/i9 since 2010, check with `cpuid`)
2. **OS**: Windows 10 20H2 or Windows 11 (x64)
3. **Build Environment**:
   - Rust toolchain compatible with `windows-drivers-rs`
   - WDK (Windows Driver Kit)
   - Visual Studio with Windows driver development components
4. **Privileges**: Administrator + Test Signing enabled (`bcdedit /set testsigning on`)

## Build & Install

```bash
# From project root
cargo build --target x86_64-pc-windows-msvc --release
# Driver will be in target/x86_64-pc-windows-msvc/release/vt_codex.sys (or similar)

# Install and start (requires admin)
sc create VtCodex binPath= "C:\path\to\vt-codex.sys" type= kernel
sc start VtCodex
```

## Basic Usage (User-mode Control Application)

The driver exposes a user-mode interface (IOCTL or named pipe) for controlling memory operations.

### Example: Read Memory from Target Process

```rust
// Example user-mode client (to be implemented in follow-up tasks)
use vt_codex_client::{VtCodexClient, MemoryOperation};

fn main() -> Result<()> {
    let client = VtCodexClient::new()?;
    
    // Target a specific process
    client.set_target_process("target.exe")?;
    
    // Read 64 bytes from virtual address 0x7FF8XXXX
    let data = client.read_memory(0x7FF812345678, 64)?;
    println!("Read {} bytes: {:02X?}", data.len(), &data[..32]);
    
    // Write back modified data
    client.write_memory(0x7FF812345678, &modified_data)?;
    
    Ok(())
}
```

### Available Operations

1. **Target Process**: `set_target_process(pid_or_name)`
2. **Read Memory**: `read_memory(virtual_address, size)`
3. **Write Memory**: `write_memory(virtual_address, data)`
4. **Query Status**: Check active hooks and system state
5. **Unhook**: Remove all EPT hooks cleanly

## Verification Steps

### 1. Confirm Stealth

```bash
# In target process (using x64dbg or Process Hacker)
# - No unexpected page permission changes
# - No suspicious threads or modules
# - Timing measurements should show no anomalies
```

### 2. Test Memory Operations

- Read known value from target process (e.g. health in a game)
- Modify value and observe effect in target
- Verify target process shows no signs of external interference

### 3. System Stability

- Monitor for BSODs under load
- Check DbgPrint logs in DebugView
- Verify driver can be unloaded cleanly (`sc stop VtCodex`)

## Logging

Driver uses `DbgPrint` extensively:

- `INFO`: Normal operations
- `WARN`: Potential detection vectors
- `ERROR`: VMX/EPT failures (should never happen in production)
- `DEBUG`: Detailed VMEXIT reasons and EPT state

Use **DebugView** from Sysinternals to monitor in real-time.

## Next Steps After This Quickstart

1. Run `/speckit.tasks` to generate ordered implementation tasks
2. Follow the 5-phase implementation plan in `plan.md`
3. Implement user-mode client library
4. Add comprehensive test suite (including anti-detection test cases)
5. Performance tuning for production stealth scenarios

**Warning**: This is a powerful security research tool. Use responsibly and only on systems you own or have explicit permission to analyze.

**See**: `plan.md` for detailed technical architecture and `research.md` for design decisions.