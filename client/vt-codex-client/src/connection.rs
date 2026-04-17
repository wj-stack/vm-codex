use crate::error::ClientError;
use crate::models::ClientConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connected,
    Degraded,
}

#[derive(Debug)]
pub struct DriverConnection {
    pub config: ClientConfig,
    pub state: ConnectionState,
}

impl DriverConnection {
    pub fn connect(config: ClientConfig) -> Result<Self, ClientError> {
        if config.device_path.trim().is_empty() {
            return Err(ClientError::DriverNotLoaded("设备路径为空".into()));
        }
        Ok(Self {
            config,
            state: ConnectionState::Connected,
        })
    }

    pub fn ensure_connected(&self) -> Result<(), ClientError> {
        match self.state {
            ConnectionState::Connected => Ok(()),
            ConnectionState::Degraded => Err(ClientError::Timeout(
                "驱动连接处于降级状态，请稍后重试或重连".into(),
            )),
            ConnectionState::Disconnected => {
                Err(ClientError::DriverNotLoaded("驱动连接不可用".into()))
            }
        }
    }

    pub fn mark_degraded(&mut self) {
        self.state = ConnectionState::Degraded;
    }

    pub fn mark_disconnected(&mut self) {
        self.state = ConnectionState::Disconnected;
    }

    pub fn reconnect(&mut self) -> Result<(), ClientError> {
        if self.config.device_path.trim().is_empty() {
            return Err(ClientError::DriverNotLoaded("设备路径为空".into()));
        }
        self.state = ConnectionState::Connected;
        Ok(())
    }
}
