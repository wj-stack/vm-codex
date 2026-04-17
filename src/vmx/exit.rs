//! VMEXIT handler - the heart of the hypervisor.
//! Handles EPT Violation, VMCALL, MTF (Monitor Trap Flag), etc.

use crate::ept::table::EptTable;
use crate::hypercall::handler::HypercallHandler;
use crate::utils::debug::*;
use wdk_sys::*;

#[repr(u32)]
#[allow(dead_code)]
enum VmExitReason {
    VMCALL = 18,
    EPT_VIOLATION = 48,
    MONITOR_TRAP_FLAG = 59,
    // ... other reasons
}

/// Main VMEXIT dispatcher
pub struct ExitHandler {
    ept_table: EptTable,
    hook_manager_active: bool,
}

impl ExitHandler {
    pub fn new(ept_table: EptTable) -> Self {
        Self {
            ept_table,
            hook_manager_active: false,
        }
    }

    /// Main VMEXIT handler
    /// This is called from the VMCS host RIP on every VMEXIT.
    /// Reference: Intel SDM Vol.3C, Chapter 25 - VM-Exit Handling
    pub unsafe fn handle_vmexit(&mut self, exit_reason: u32, exit_qualification: u64) -> NTSTATUS {
        match exit_reason {
            x if x == VmExitReason::VMCALL as u32 => {
                // Hypercall for memory read/write from guest
                let rax = 0; // In real implementation, read from guest registers via VMREAD
                let rbx = 0;
                let rcx = 0;
                let rdx = 0;
                
                info!("VMEXIT: VMCALL (hypercall 0x{:X})", rax);
                HypercallHandler::handle_vmcall(rax, rbx, rcx, rdx)
            }
            
            x if x == VmExitReason::EPT_VIOLATION as u32 => {
                // This is the core of EPT Hook stealth technique
                info!("VMEXIT: EPT Violation (qualification=0x{:X})", exit_qualification);
                
                // TODO: Check if this is one of our hooked pages
                // If yes: switch to shadow page, set MTF for single-step, then restore
                // This is what makes the hook "invisible"
                
                // For now, just log
                warn!("EPT Violation - this should trigger shadow page redirection");
                STATUS_SUCCESS
            }
            
            x if x == VmExitReason::MONITOR_TRAP_FLAG as u32 => {
                info!("VMEXIT: Monitor Trap Flag (MTF) - single-step complete");
                // After executing original instruction in shadow page, we land here.
                // Restore original EPT mapping to maintain stealth.
                STATUS_SUCCESS
            }
            
            _ => {
                warn!("Unhandled VMEXIT reason: {}", exit_reason);
                STATUS_SUCCESS // Don't crash the system
            }
        }
    }
}
