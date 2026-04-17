use thiserror::Error;

#[derive(Debug, Clone, Copy)]
pub enum ClientErrorCode {
    DriverNotLoaded,
    AccessDenied,
    InvalidTarget,
    InvalidAddress,
    Timeout,
    DeviceIoError,
    Internal,
}

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("驱动未加载: {0}")]
    DriverNotLoaded(String),
    #[error("权限不足: {0}")]
    AccessDenied(String),
    #[error("目标进程无效: {0}")]
    InvalidTarget(String),
    #[error("目标地址无效: {0}")]
    InvalidAddress(String),
    #[error("请求超时: {0}")]
    Timeout(String),
    #[error("设备通信失败: {0}")]
    DeviceIoError(String),
    #[error("内部错误: {0}")]
    Internal(String),
}

impl ClientError {
    pub fn suggestion(&self) -> &'static str {
        match self {
            Self::DriverNotLoaded(_) => "请先确认内核驱动已成功加载并处于运行状态。",
            Self::AccessDenied(_) => "请使用管理员权限运行客户端后重试。",
            Self::InvalidTarget(_) => "请确认 PID 或进程名有效，并且目标进程仍在运行。",
            Self::InvalidAddress(_) => "请检查地址范围和读取长度，避免越界。",
            Self::Timeout(_) => "请提高超时参数并检查系统负载。",
            Self::DeviceIoError(_) => "请检查设备路径和驱动版本兼容性。",
            Self::Internal(_) => "请查看详细日志并上报错误信息。",
        }
    }
}
