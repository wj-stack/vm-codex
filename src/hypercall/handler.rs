//! Hypercall (VMCALL) interface for Guest -> Hypervisor communication.
//! Used to implement memory read/write from user-mode or hooked processes.

use crate::utils::debug::*;
use wdk_sys::*;

#[repr(u64)]
#[allow(dead_code)]
pub enum HypercallNumber {
    ReadPhysical = 0x1000,
    WritePhysical = 0x1001,
    SetTargetProcess = 0x1002,
    QueryStatus = 0x1003,
}

/// Hypercall handler - core of the memory read/write functionality
pub struct HypercallHandler;

impl HypercallHandler {
    /// Handle VMCALL exit (VMEXIT reason 18)
    /// Reference: Intel SDM Vol.3C, Section 25.1.2 - VMCALL Instruction
    pub unsafe fn handle_vmcall(rax: u64, rbx: u64, rcx: u64, rdx: u64) -> NTSTATUS {
        let hypercall = rax;

        match hypercall {
            x if x == HypercallNumber::ReadPhysical as u64 => {
                info!("Hypercall: READ_PHYSICAL (GPA=0x{:X}, size={})", rbx, rcx);
                // TODO: Read from Guest Physical Address using EPT mapping
                // Must be completely stealth - no page faults in guest
                STATUS_SUCCESS
            }
            x if x == HypercallNumber::WritePhysical as u64 => {
                info!("Hypercall: WRITE_PHYSICAL (GPA=0x{:X}, size={})", rbx, rcx);
                // TODO: Write to Guest Physical Address
                // Use shadow page technique for stealth
                STATUS_SUCCESS
            }
            x if x == HypercallNumber::SetTargetProcess as u64 => {
                info!("Hypercall: SET_TARGET_PROCESS (PID={})", rbx);
                // TODO: Update HookManager target
                STATUS_SUCCESS
            }
            _ => {
                warn!("Unknown hypercall: 0x{:X}", hypercall);
                STATUS_INVALID_PARAMETER
            }
        }
    }
}
