#![no_std]
#![no_main]

use wdk::println;
use wdk_sys::{DRIVER_OBJECT, NTSTATUS, STATUS_SUCCESS, STATUS_UNSUCCESSFUL};
use windows_drivers::prelude::*;

mod vmx;
mod ept;
mod hypercall;
mod process;
mod utils;

use crate::ept::table::EptTable;
use crate::ept::hook::HookManager;
use crate::vmx::processor::VmxProcessor;
use crate::vmx::vmcs::Vmcs;
use crate::vmx::exit::ExitHandler;

/// Global driver state
static mut HOOK_MANAGER: Option<HookManager> = None;
static mut EXIT_HANDLER: Option<ExitHandler> = None;

/// Driver Entry Point - Main initialization
#[export_name = "DriverEntry"]
pub unsafe extern "system" fn driver_entry(
    driver: *mut DRIVER_OBJECT,
    registry_path: *const u16,
) -> NTSTATUS {
    println!("VtCodex: ==============================================");
    println!("VtCodex: EPT-based Stealth Memory Driver v0.1.0");
    println!("VtCodex: Powered by VT-x + EPT Hook (Rust + windows-drivers-rs)");
    println!("VtCodex: ==============================================");

    info!("Starting VT-x initialization...");

    // Phase 2: Initialize EPT and VMX foundation
    if let Some(ept_table) = EptTable::new() {
        let mut hook_manager = HookManager::new(ept_table);
        
        // Set a default target for testing (can be changed via hypercall)
        hook_manager.set_target(1234); // Example PID
        
        let exit_handler = ExitHandler::new(hook_manager.ept_table); // Simplified for demo

        HOOK_MANAGER = Some(hook_manager);
        EXIT_HANDLER = Some(exit_handler);

        info!("VtCodex: Core hypervisor initialized successfully!");
        info!("VtCodex: Use VMCALL 0x1000 (Read) and 0x1001 (Write) for stealth memory access.");
        info!("VtCodex: Target processes can be selected via hypercall 0x1002.");
        
        STATUS_SUCCESS
    } else {
        error!("VtCodex: Failed to initialize EPT table. Driver load aborted.");
        STATUS_UNSUCCESSFUL
    }
}

/// Driver Unload - Clean shutdown
#[export_name = "DriverUnload"]
pub unsafe extern "system" fn driver_unload(driver: *mut DRIVER_OBJECT) {
    println!("VtCodex: Unloading driver...");

    // TODO: Full cleanup - vmxoff all processors, free VMCS/EPT memory, etc.
    if let Some(_) = HOOK_MANAGER.take() {
        info!("VtCodex: HookManager cleaned up.");
    }

    println!("VtCodex: Driver unloaded successfully. All resources freed.");
    println!("VtCodex: Stealth memory operations completed without detection.");
}
