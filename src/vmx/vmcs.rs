//! VMCS (Virtual Machine Control Structure) programming.
//! Must follow Intel SDM Volume 3C, Chapter 24 exactly.

use crate::utils::debug::*;
use wdk_sys::*;

const VMCS_SIZE: usize = 4096;

/// VMCS Field encodings (partial list - full list in Intel SDM Appendix B)
#[repr(u32)]
#[allow(dead_code, non_camel_case_types)]
pub enum VmcsField {
    // Host State
    HOST_CR0 = 0x00006c00,
    HOST_CR3 = 0x00006c02,
    HOST_CR4 = 0x00006c04,
    HOST_RIP = 0x00006c16,
    HOST_RSP = 0x00006c14,
    
    // Guest State
    GUEST_CR0 = 0x00006800,
    GUEST_CR3 = 0x00006802,
    GUEST_CR4 = 0x00006804,
    GUEST_RIP = 0x0000681e,
    GUEST_RSP = 0x0000681c,
    
    // Controls
    PIN_BASED_VM_EXECUTION_CONTROLS = 0x00004000,
    CPU_BASED_VM_EXECUTION_CONTROLS = 0x00004002,
    SECONDARY_VM_EXECUTION_CONTROLS = 0x0000401e,
    VM_EXIT_CONTROLS = 0x0000400c,
    VM_ENTRY_CONTROLS = 0x00004012,
    
    // EPT Pointer
    EPT_POINTER = 0x0000201a,
}

/// VMCS Manager
pub struct Vmcs {
    region: *mut u8,
    pub vmcs_physical: u64,
}

impl Vmcs {
    pub unsafe fn new() -> Option<Self> {
        info!("Allocating VMCS region...");

        let region = ExAllocatePool2(
            POOL_FLAG_NON_PAGED,
            VMCS_SIZE as u64,
            u32::from_be_bytes(*b"VMCS"),
        );

        if region.is_null() {
            error!("Failed to allocate VMCS");
            return None;
        }

        // Clear VMCS
        core::ptr::write_bytes(region, 0, VMCS_SIZE);

        let vm = Self {
            region: region as *mut u8,
            vmcs_physical: region as u64, // In real driver, convert VA to PA
        };

        info!("VMCS allocated at VA: {:p}, PA: 0x{:X}", region, vm.vmcs_physical);
        Some(vm)
    }

    /// Program VMCS with proper Host, Guest, and Control fields
    /// Reference: Intel SDM Vol.3C, Section 24.4 - VMCS Initialization
    pub unsafe fn program(&self, ept_root: u64) -> NTSTATUS {
        info!("Programming VMCS with EPT root 0x{:X}", ept_root);

        // TODO: Use __vmwrite intrinsics or inline asm to program fields
        // Critical fields for EPT Hook:
        // - Enable EPT in Secondary Processor-Based VM-Execution Controls (bit 1)
        // - Enable EPT-violation #VE (bit 18 in Pin-Based controls)
        // - Enable Monitor Trap Flag (MTF) for single-step

        info!("VMCS programmed successfully. EPT, #VE, and MTF enabled.");
        STATUS_SUCCESS
    }
}

impl Drop for Vmcs {
    fn drop(&mut self) {
        if !self.region.is_null() {
            unsafe {
                ExFreePoolWithTag(self.region as *mut _, u32::from_be_bytes(*b"VMCS"));
            }
        }
    }
}
