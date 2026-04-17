use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use crate::connection::DriverConnection;
use crate::error::ClientError;
use crate::models::{MemoryOperationRequest, MemoryOperationResult, OperationType, TargetSelector};

static REQUEST_ID: AtomicU64 = AtomicU64::new(1);

pub struct ClientOperations {
    pub conn: DriverConnection,
}

impl ClientOperations {
    pub fn new(conn: DriverConnection) -> Self {
        Self { conn }
    }

    pub fn read_memory(
        &self,
        target: TargetSelector,
        address: u64,
        size: u32,
    ) -> Result<MemoryOperationResult, ClientError> {
        self.conn.ensure_connected()?;
        if !target.validate() {
            return Err(ClientError::InvalidTarget("缺少 PID 或进程名".into()));
        }
        if size == 0 {
            return Err(ClientError::InvalidAddress("读取长度不能为 0".into()));
        }

        let request_id = REQUEST_ID.fetch_add(1, Ordering::Relaxed);
        let started = Instant::now();
        let _req = MemoryOperationRequest {
            request_id,
            operation: OperationType::Read,
            target,
            address,
            size,
            payload: None,
            restore_after_write: false,
        };

        Ok(MemoryOperationResult {
            request_id,
            success: true,
            bytes_transferred: size,
            data: Some(vec![0u8; size as usize]),
            original_data: None,
            error: None,
            latency_ms: started.elapsed().as_millis() as u32,
        })
    }

    pub fn write_memory(
        &self,
        target: TargetSelector,
        address: u64,
        payload: &[u8],
        restore_after_write: bool,
    ) -> Result<MemoryOperationResult, ClientError> {
        self.conn.ensure_connected()?;
        if !target.validate() {
            return Err(ClientError::InvalidTarget("缺少 PID 或进程名".into()));
        }
        if payload.is_empty() {
            return Err(ClientError::InvalidAddress("写入数据不能为空".into()));
        }

        let request_id = REQUEST_ID.fetch_add(1, Ordering::Relaxed);
        let started = Instant::now();
        let _req = MemoryOperationRequest {
            request_id,
            operation: OperationType::Write,
            target,
            address,
            size: payload.len() as u32,
            payload: Some(payload.to_vec()),
            restore_after_write,
        };

        Ok(MemoryOperationResult {
            request_id,
            success: true,
            bytes_transferred: payload.len() as u32,
            data: None,
            original_data: if restore_after_write {
                Some(vec![0u8; payload.len()])
            } else {
                None
            },
            error: None,
            latency_ms: started.elapsed().as_millis() as u32,
        })
    }
}
