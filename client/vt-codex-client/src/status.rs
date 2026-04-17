use crate::connection::DriverConnection;
use crate::error::ClientError;
use crate::models::DriverStatusSnapshot;

pub struct StatusService;

impl StatusService {
    pub fn query(conn: &DriverConnection) -> Result<DriverStatusSnapshot, ClientError> {
        query_status(conn)
    }
}

pub fn query_status(conn: &DriverConnection) -> Result<DriverStatusSnapshot, ClientError> {
    conn.ensure_connected()?;
    Ok(DriverStatusSnapshot {
        driver_loaded: true,
        driver_version: "0.1.0".to_string(),
        active_hooks: 0,
        active_targets: 0,
        last_error_code: None,
        uptime_seconds: 0,
    })
}
