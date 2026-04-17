//! EPT Entry definitions.
//! Must exactly match Intel SDM Volume 3C, Section 28.2.2 (EPT Paging Structure Entries).

#![allow(dead_code)]

use core::fmt;

/// 64-bit EPT Entry (PML4E, PDPTE, PDE, PTE)
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct EptEntry {
    pub value: u64,
}

impl EptEntry {
    /// Create a new EPT entry
    pub const fn new() -> Self {
        Self { value: 0 }
    }

    /// Set physical page number (bits 51:12)
    pub fn set_pfn(&mut self, pfn: u64) {
        self.value = (self.value & !0x000f_ffff_ffff_f000) | ((pfn & 0x000f_ffff_ffff_f) << 12);
    }

    /// Set read permission
    pub fn set_read(&mut self, read: bool) {
        if read {
            self.value |= 1;
        } else {
            self.value &= !1u64;
        }
    }

    /// Set write permission
    pub fn set_write(&mut self, write: bool) {
        if write {
            self.value |= 2;
        } else {
            self.value &= !2u64;
        }
    }

    /// Set execute permission
    pub fn set_execute(&mut self, execute: bool) {
        if execute {
            self.value |= 4;
        } else {
            self.value &= !4u64;
        }
    }

    /// Set memory type (bits 5:3)
    pub fn set_memory_type(&mut self, mem_type: u8) {
        self.value = (self.value & !0x38) | ((mem_type as u64 & 0x7) << 3);
    }

    /// Mark as present (valid mapping)
    pub fn set_present(&mut self, present: bool) {
        if present {
            self.value |= 1; // Read bit also indicates present in EPT
        }
    }

    /// Convert to physical address for VMCS
    pub fn as_physical_address(&self) -> u64 {
        self.value
    }
}

impl fmt::Debug for EptEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EptEntry")
            .field("value", &format_args!("0x{:016X}", self.value))
            .field("read", &((self.value & 1) != 0))
            .field("write", &((self.value & 2) != 0))
            .field("execute", &((self.value & 4) != 0))
            .finish()
    }
}
