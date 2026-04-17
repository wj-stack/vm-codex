use anyhow::Result;
use vt_codex_client::{status::query_status, ClientConfig, DriverConnection};

pub fn run() -> Result<()> {
    let conn = DriverConnection::connect(ClientConfig::default())?;
    let status = query_status(&conn)?;
    crate::output::print_status_line("driver_loaded", status.driver_loaded);
    crate::output::print_status_line("driver_version", status.driver_version);
    crate::output::print_status_line("active_hooks", status.active_hooks);
    crate::output::print_status_line("active_targets", status.active_targets);
    Ok(())
}
