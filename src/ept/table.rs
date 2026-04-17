//! EPT Table management.
//! Implements 4-level EPT (PML4 → PDPT → PD → PT) as described in Intel SDM Vol.3C Chapter 28.

use super::entry::EptEntry;
use crate::utils::debug::*;
use core::ptr;
use wdk_sys::*;

const EPT_PAGE_SIZE: usize = 4096;
const EPT_ENTRIES_PER_PAGE: usize = 512;

/// EPT Table manager
pub struct EptTable {
    pml4: *mut EptEntry,        // Level 4 - PML4
    pub root_physical: u64,     // Physical address of PML4 (for VMCS EPT_POINTER)
}

impl EptTable {
    /// Create and initialize a new EPT table with identity mapping
    pub unsafe fn new() -> Option<Self> {
        info!("Creating new EPT table...");

        // Allocate 4KB aligned PML4 (must be page aligned)
        let pml4_va = ExAllocatePool2(
            POOL_FLAG_NON_PAGED,
            (EPT_PAGE_SIZE * 4) as u64, // PML4 + some PDPT/PD/PT for demo
            u32::from_be_bytes(*b"EPT0"),
        );

        if pml4_va.is_null() {
            error!("Failed to allocate EPT PML4");
            return None;
        }

        let pml4 = pml4_va as *mut EptEntry;
        ptr::write_bytes(pml4, 0, EPT_ENTRIES_PER_PAGE);

        // TODO: Build full identity mapping (GPA == HPA for all memory)
        // This is a complex operation that should be done in Phase 2.

        let root_pa = pml4_va as u64; // In real driver we need to get physical address

        let table = Self {
            pml4,
            root_physical: root_pa,
        };

        info!("EPT table created successfully. Root PA: 0x{:X}", root_pa);
        Some(table)
    }

    /// Map a guest physical address to host physical address with permissions
    pub unsafe fn map_gpa(&mut self, gpa: u64, hpa: u64, read: bool, write: bool, execute: bool) {
        // This is a stub. Full 4-level walk will be implemented in later tasks.
        // Reference: Intel SDM Vol.3C, Figure 28-1 (EPT Translation)
        debug!("Mapping GPA 0x{:X} -> HPA 0x{:X} (R:{},W:{},X:{})", gpa, hpa, read, write, execute);
    }

    /// Hook a specific page by changing EPT entry to point to shadow page
    pub unsafe fn hook_page(&mut self, gpa: u64, shadow_hpa: u64) {
        warn!("EPT Hook activated for GPA 0x{:X} -> Shadow 0x{:X}", gpa, shadow_hpa);
        // This will trigger EPT Violation (#VE) on next access to this page.
        // Core of the stealth hook technique.
    }
}

impl Drop for EptTable {
    fn drop(&mut self) {
        if !self.pml4.is_null() {
            unsafe {
                ExFreePoolWithTag(self.pml4 as *mut _, u32::from_be_bytes(*b"EPT0"));
            }
        }
    }
}
