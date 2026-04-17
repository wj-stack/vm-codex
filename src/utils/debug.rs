//! Debug logging utilities using DbgPrint for kernel debugging.
//! All logs are prefixed with "VtCodex:" for easy filtering in DebugView.

#![allow(unused)]

use wdk::println;

/// Info level logging
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        wdk::println!("[VtCodex:INFO] {}", format_args!($($arg)*));
    };
}

/// Warning level logging
#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        wdk::println!("[VtCodex:WARN] {}", format_args!($($arg)*));
    };
}

/// Error level logging
#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        wdk::println!("[VtCodex:ERROR] {}", format_args!($($arg)*));
    };
}

/// Debug level logging (only in debug builds)
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        wdk::println!("[VtCodex:DEBUG] {}", format_args!($($arg)*));
    };
}
