use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientConfig {
    pub device_path: String,
    pub request_timeout_ms: u32,
    pub verbose_logging: bool,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            device_path: r"\\.\VtCodex".to_string(),
            request_timeout_ms: 3_000,
            verbose_logging: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetSelector {
    pub pid: Option<u32>,
    pub process_name: Option<String>,
}

impl TargetSelector {
    pub fn validate(&self) -> bool {
        self.pid.is_some() || self.process_name.as_ref().is_some_and(|v| !v.is_empty())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum OperationType {
    Read,
    Write,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryOperationRequest {
    pub request_id: u64,
    pub operation: OperationType,
    pub target: TargetSelector,
    pub address: u64,
    pub size: u32,
    pub payload: Option<Vec<u8>>,
    pub restore_after_write: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryOperationResult {
    pub request_id: u64,
    pub success: bool,
    pub bytes_transferred: u32,
    pub data: Option<Vec<u8>>,
    pub original_data: Option<Vec<u8>>,
    pub error: Option<String>,
    pub latency_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DriverStatusSnapshot {
    pub driver_loaded: bool,
    pub driver_version: String,
    pub active_hooks: u32,
    pub active_targets: u32,
    pub last_error_code: Option<u32>,
    pub uptime_seconds: u64,
}
