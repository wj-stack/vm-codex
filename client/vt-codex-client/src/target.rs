use crate::error::ClientError;
use crate::models::TargetSelector;
use std::collections::BTreeMap;

pub fn by_pid(pid: u32) -> Result<TargetSelector, ClientError> {
    if pid == 0 {
        return Err(ClientError::InvalidTarget("PID 不能为 0".into()));
    }
    Ok(TargetSelector {
        pid: Some(pid),
        process_name: None,
    })
}

pub fn by_name(process_name: &str) -> Result<TargetSelector, ClientError> {
    if process_name.trim().is_empty() {
        return Err(ClientError::InvalidTarget("进程名不能为空".into()));
    }
    Ok(TargetSelector {
        pid: None,
        process_name: Some(process_name.to_string()),
    })
}

#[derive(Default)]
pub struct TargetContextManager {
    active: BTreeMap<String, TargetSelector>,
}

impl TargetContextManager {
    pub fn upsert(&mut self, key: impl Into<String>, selector: TargetSelector) -> Result<(), ClientError> {
        if !selector.validate() {
            return Err(ClientError::InvalidTarget("目标选择器无效".into()));
        }
        self.active.insert(key.into(), selector);
        Ok(())
    }

    pub fn remove(&mut self, key: &str) -> Option<TargetSelector> {
        self.active.remove(key)
    }

    pub fn count(&self) -> usize {
        self.active.len()
    }
}
