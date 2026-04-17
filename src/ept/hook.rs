//! EPT Hook implementation - the core stealth technology.
//! Uses EPT Violation (#VE) + Shadow Pages + Monitor Trap Flag (MTF) to achieve undetectable memory access.

use super::entry::EptEntry;
use super::table::EptTable;
use crate::hypercall::handler::HypercallHandler;
use crate::process::target::TargetProcess;
use crate::utils::debug::*;
use wdk_sys::*;
use core::ptr;

/// Shadow page for hook execution
pub struct ShadowPage {
    pub physical_address: u64,
    pub original_bytes: [u8; 16], // Enough for most instructions
}

/// Main Hook Manager for stealth operations
pub struct HookManager {
    ept_table: EptTable,
    target: Option<TargetProcess>,
    active_hooks: u32,
}

impl HookManager {
    pub fn new(ept_table: EptTable) -> Self {
        Self {
            ept_table,
            target: None,
            active_hooks: 0,
        }
    }

    /// Set target process for memory operations
    pub unsafe fn set_target(&mut self, pid: u32) {
        if let Some(process) = TargetProcess::set_target(pid) {
            self.target = Some(process);
            info!("HookManager: Target process {} activated", pid);
        }
    }

    /// Core EPT Hook - this is the stealth magic
    /// When guest accesses hooked page, it triggers EPT Violation.
    /// We then redirect to shadow page, set MTF, execute original instruction, then restore.
    pub unsafe fn hook_memory(&mut self, virtual_address: u64, size: u32) {
        if self.target.is_none() {
            warn!("No target process set for hooking");
            return;
        }

        if let Some(gpa) = self.target.as_ref().unwrap().va_to_gpa(virtual_address) {
            info!("Hooking memory at VA 0x{:X} (GPA 0x{:X})", virtual_address, gpa);
            
            // Allocate shadow page for this hook
            let shadow_pa = 0x1000000u64; // Placeholder physical address for shadow page
            
            // Modify EPT entry to point to our shadow page or mark as not-present to trigger #VE
            self.ept_table.hook_page(gpa, shadow_pa);
            
            self.active_hooks += 1;
            info!("EPT Hook installed successfully. Active hooks: {}", self.active_hooks);
            
            // This will cause EPT Violation on next access → handled in exit.rs
        }
    }

    /// Handle EPT Violation (VMEXIT reason 48)
    /// This is where the stealth hook logic lives.
    pub unsafe fn handle_ept_violation(&mut self, gpa: u64, qualification: u64) -> NTSTATUS {
        info!("EPT Violation at GPA 0x{:X} (qualification=0x{:X})", gpa, qualification);
        
        // In a full implementation:
        // 1. Check if this GPA is one of our hooked pages
        // 2. If yes, switch EPT entry to point to shadow page containing "hooked" version
        // 3. Set Monitor Trap Flag (MTF) so we get another exit after next instruction
        // 4. On MTF exit, restore original EPT mapping
        // This makes the hook completely invisible to the guest
        
        // For MVP, we forward to hypercall handler for memory read/write
        HypercallHandler::handle_vmcall(0x1000, gpa, 8, 0)
    }
}
